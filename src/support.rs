//! The game glue of the item-network core: block entities, the disk cache, the
//! grid's menu and the commands.
//!
//! In the SDK layout this is an ordinary module of the mod crate. The rules
//! themselves live in [`crate::runtime`], which has no `mod_api` types; this
//! module only reads the game, calls the runtime and writes the result back.
//!
//! The game gives every block entity its own slots, so the grid cannot write a
//! drive's slots. The port keeps a per-disk cache here: a drive's tick mirrors
//! its disk items into the cache (or writes a change back), and the grid's tick
//! aggregates the cache of every drive in its network and reconciles the menu
//! slots the player changed. A drive is at most one tick behind a grid change,
//! and the disk's item component is the truth whenever the drive is loaded and
//! not mid-write.
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

use mod_api::item::containers::ModBlockEntityFields;
use mod_api::{
    self, BlockDropsEvent, BlockEntityEvent, BlockEntityItemError, BlockEntityPart, BlockEntityRef,
    BlockEntitySubmitEvent, BlockEntityTickEvent, BlockEntityTicksEvent, BlockKey, BlockPart,
    BlockState, ClientHost, Command, CommandArgumentValue, CommandInvocation, CommandSource,
    Component, Compound, CraftingGrid, CraftingRecipeCodec, CraftingRecipeKind, DrawContext,
    ENERGY, Flow, GameMode, Hand, Host, HostSide, HostTransaction, ITEM_ENERGY, ITEMS, Identifier,
    InteractionResult, ItemDrop, ItemKey, ItemPart, ItemPlace, ItemResource, ItemStack, LevelHost,
    LevelRef, LevelSide, LootDropsEvent, MenuButtonEvent, MenuClickedEvent, MenuClosedEvent,
    MenuContainer, MenuPart, MenuRef, MenuReplace, MenuSlotBacking, MenuSlotRulesEvent,
    ModBlockEntityView, ModContainer, ModEnergyBuffer, OnBlockPlacedByEvent,
    OnDestroyedByPlayerEvent, PlayerRef, RecipeInput, RecipeMatch, RegisterCommandsEvent,
    Registrar, RegistrationContext, RightClickBlockEvent, RunModCommandEvent, Screen,
    ScreenCharTypedPreEvent, ScreenClickEvent, ScreenDrawEvent, ScreenEvent,
    ScreenKeyPressedPreEvent, ScreenSlot, ServerHost, ServerTickEvent, ServerTickPhase,
    StateForPlacementEvent, Tag, Text, UseItemEvent, UseItemOnEvent, UseOnEvent, WorldPhase,
};

use crate::runtime::{
    self, Binding, CAPACITY_1K, CraftSlot, CraftTake, Cursor, DETECTOR_AMOUNT_BUTTONS,
    DETECTOR_AMOUNT_COMMIT, DETECTOR_AMOUNT_MAX, DETECTOR_DATA_SLOTS, DETECTOR_FOCUS_BUTTON,
    DETECTOR_FUZZY_BUTTON, DETECTOR_ID, DETECTOR_MODE_BUTTON, DRIVE_SLOTS, Delta, Destination,
    DetectorControl, DetectorMode, Disk, DiskCapacity, DiskSlotPlan, Face, Fit, GRID_SLOTS, Held,
    Kind, MonitorAction, MonitorState, Node, PORTABLE_VIEW_SLOTS, Place, Plan, PortableUse,
    Promises, Refusal, Region, RemainderRoute, ResultTake, STORAGE_MONITOR_ID, StorageFilter,
    StorageFilterMode, Stored, ViewKey, WirelessUse, apply_detector_fuzzy, apply_detector_press,
    detector_activated, detector_amount, detector_control_at, detector_data_amount,
    detector_data_fuzzy, detector_data_mode, detector_field_backspace, detector_field_type,
    detector_field_value, detector_menu_data, detector_mode, detector_mode_name, detector_press,
    detector_signal, disk_capacity, extract, insert, monitor_amount, monitor_extract,
    monitor_insert, network, parse_monitor_action, plan_click, view_with,
};

/// The five content ids of the slice, exactly as the content declares them.
const CONTROLLER: &str = "refinedstorage:controller";
const CABLE: &str = "refinedstorage:cable";
const DISK_DRIVE: &str = "refinedstorage:disk_drive";
const GRID: &str = "refinedstorage:grid";
const DISK: &str = "refinedstorage:1k_storage_disk";
/// The other disk sizes (slice 11): upstream's `ItemStorageVariant` — 4k, 16k,
/// 64k, and the creative disk, whose variant carries no capacity at all.
const DISK_4K: &str = "refinedstorage:4k_storage_disk";
const DISK_16K: &str = "refinedstorage:16k_storage_disk";
const DISK_64K: &str = "refinedstorage:64k_storage_disk";
const DISK_CREATIVE: &str = "refinedstorage:creative_storage_disk";
/// The wireless transmitter (slice 3): a network node that joins through its
/// facing side and answers whether a player may use its network.
const TRANSMITTER: &str = "refinedstorage:wireless_transmitter";
/// The wireless grid (slice 4): a network-bound item that opens its network's
/// 9×6 grid view from anywhere inside a transmitter's range.
const WIRELESS_GRID: &str = "refinedstorage:wireless_grid";
/// The importer and exporter (slice 7): the network's two transfer blocks,
/// each working on the neighbour its `facing` points at.
const IMPORTER: &str = "refinedstorage:importer";
const EXPORTER: &str = "refinedstorage:exporter";
/// The external storage (slice 14): a network node that exposes the inventory
/// it faces through the same `ITEMS` capability the transfer machines use.
const EXTERNAL_STORAGE: &str = "refinedstorage:external_storage";
/// The interface (slice 15): nine intermediate storage slots exposed as `ITEMS`
/// on every side, into which the network exports its configured resources.
const INTERFACE: &str = "refinedstorage:interface";
/// The relay (slice 16): two network nodes in one block, joining the input
/// network on every face but its `facing` and the output network on that face.
const RELAY: &str = "refinedstorage:relay";
/// The portable grid (slice 26): a standalone grid whose storage is the disk
/// in its one slot - an item that opens the view, and the in-world block that
/// opens the same view at its position.
const PORTABLE_GRID: &str = "refinedstorage:portable_grid";
/// The crafting grid (slice 27): a network grid whose menu carries a 3x3
/// crafting matrix and a result slot beside the view.
const CRAFTING_GRID: &str = "refinedstorage:crafting_grid";
/// The pattern grid (slice 28): a network grid whose menu encodes a crafting
/// pattern from its 3x3 matrix.
const PATTERN_GRID: &str = "refinedstorage:pattern_grid";
/// The pattern item: the blank item the grid encodes into, and what carries
/// the encoded state.
const PATTERN_ITEM: &str = "refinedstorage:pattern";
/// The component an encoded pattern's state lives in on the pattern item.
const PATTERN_COMPONENT: &str = "refinedstorage:pattern";
/// The pattern grid's menu: six rows, the block grid's 9x6 panel split into
/// the 3x3 matrix, the result, the pattern input, the encoded output and the
/// view (`runtime::{PATTERN_MATRIX, PATTERN_RESULT, PATTERN_INPUT,
/// PATTERN_OUTPUT, PATTERN_VIEW_SLOTS}`); its processing layout is the same
/// panel with nine input cells, nine output cells, the pattern input and
/// output and a smaller view (`runtime::{PROCESSING_INPUT, PROCESSING_OUTPUT,
/// PROCESSING_PATTERN_INPUT, PROCESSING_PATTERN_OUTPUT, PROCESSING_VIEW_SLOTS}`).
const PATTERN_GRID_TITLE: &str = "Pattern Grid";
const PATTERN_GRID_ROWS: u8 = 6;
/// The pattern grid's block container: the crafting matrix 0..8, the crafting
/// result 9 (the menu's preview, never written), the pattern input 10 and
/// output 11, the processing input 12..20 and the processing output 21..29.
const PATTERN_SLOTS: usize = 30;
/// The block container's first processing input cell.
const PROCESSING_INPUT_BASE: usize = 12;
/// The block container's first processing output cell.
const PROCESSING_OUTPUT_BASE: usize = 21;
/// The block state property the pattern grid's type lives in: upstream saves
/// it on the block entity, but a command can only write a block property.
const PATTERN_TYPE_PROPERTY: &str = "pattern_type";

/// The detector block (slice 19) — same id as `runtime::DETECTOR_ID`.
const DETECTOR: &str = DETECTOR_ID;
/// Saved-NBT fields the detector's configured resource / amount / mode live in.
const DETECTOR_RESOURCE_KEY: &str = "DetectorResource";
const DETECTOR_AMOUNT_KEY: &str = "DetectorAmount";
const DETECTOR_MODE_KEY: &str = "DetectorMode";
/// The detector filter's fuzzy flag, upstream `FilterWithFuzzyMode`'s own `fm`.
const DETECTOR_FUZZY_KEY: &str = "fm";
/// The detector's menu (slice 39): one filter slot, the resource container
/// upstream's `DetectorContainerMenu` shows, plus the three data slots its
/// screen reads (mode, amount low, amount high).
const DETECTOR_MENU: &str = "refinedstorage:detector";

/// The storage monitor block (slice 20) — same id as `runtime::STORAGE_MONITOR_ID`.
const MONITOR: &str = STORAGE_MONITOR_ID;
/// The saved-NBT field the monitor's displayed resource id lives in (upstream's
/// `StorageMonitorBlockEntity` filter, written by SHIFT+right-click on the block).
const MONITOR_RESOURCE_KEY: &str = "MonitorResource";

/// The storage-block tiers (upstream `ItemStorageVariant`): four finite ones
/// and the creative one, which has no ceiling (slice 18). A storage block holds
/// its own storage, not a disk slot; its contents travel on the block item's
/// `refinedstorage:storage` component.
const STORAGE_BLOCKS: [&str; 5] = runtime::STORAGE_BLOCK_IDS;
/// The range upgrade (slice 6): +8 blocks each, at most four per transmitter
/// (upstream `RangeUpgradeItem`, registered for `WIRELESS_TRANSMITTER`).
const RANGE_UPGRADE: &str = "refinedstorage:range_upgrade";
/// The creative range upgrade (slice 6): unlimited range, creative-only, at
/// most one per transmitter (upstream `RangeUpgradeItem`, creative).
const CREATIVE_RANGE_UPGRADE: &str = "refinedstorage:creative_range_upgrade";
/// The speed upgrade (slice 7): two ticks off a machine's work interval, at
/// most four (upstream `SimpleUpgradeItem::speedUpgrade`).
const SPEED_UPGRADE: &str = "refinedstorage:speed_upgrade";
/// The stack upgrade (slice 7): one work pass moves 64 instead of 1, at most
/// one (upstream `SimpleUpgradeItem::stackUpgrade`).
const STACK_UPGRADE: &str = "refinedstorage:stack_upgrade";
/// The block-entity type this mod declares for the four network blocks.
const BE_TYPE: &str = "refinedstorage:network";
/// The item component that carries a disk's contents.
const COMPONENT: &str = "refinedstorage:storage";
/// The item component that names the transmitter a wireless grid is bound to
/// (upstream's `refinedstorage:network_location`, a `GlobalPos`).
const NETWORK_LOCATION: &str = "refinedstorage:network_location";
/// The item component a wireless grid keeps its own energy in: upstream's
/// `ItemEnergyStorage` on the grid item, an int under one component id.
const ENERGY_COMPONENT: &str = "refinedstorage:energy";
/// The item component a portable grid keeps its disk in (upstream's one-slot
/// disk inventory inside the block entity data), and the saved-data key the
/// in-world block keeps the same disk under.
const PORTABLE_DISK_COMPONENT: &str = "refinedstorage:portable_disk";
const PORTABLE_DISK_KEY: &str = "PortableDisk";
/// The crafting grid's menu: six rows, the block grid's 9x6 panel split into
/// the 3x3 matrix, the result and the view (`runtime::{CRAFTING_MATRIX,
/// CRAFTING_RESULT, CRAFTING_VIEW_SLOTS}`).
const CRAFTING_GRID_TITLE: &str = "Crafting Grid";
const CRAFTING_GRID_ROWS: u8 = 6;
/// The portable grid's menu: six rows, the block grid's 9x6 panel, its first
/// slot the disk and the other 53 the view.
const PORTABLE_GRID_TITLE: &str = "Portable Grid";
const PORTABLE_GRID_ROWS: u8 = 6;

/// The title the wireless grid's menu shows (upstream's `ContentNames.WIRELESS_GRID`).
const WIRELESS_GRID_TITLE: &str = "Wireless Grid";
/// The wireless grid's menu has six rows, the block grid's 9×6 view.
const WIRELESS_GRID_ROWS: u8 = 6;

/// The drive's menu shows one row of nine (upstream has eight; the game's
/// menu types only show 9/18/27/45/54 slots, and a menu is how a player moves
/// disks in and out).
const DRIVE_MENU: &str = "minecraft:generic_9x1";
const GRID_MENU: &str = "minecraft:generic_9x6";
/// The transmitter's upgrade slots: upstream's `UpgradeContainer` default size
/// is 4, the container its `WirelessTransmitterBlockEntity` builds.
const TRANSMITTER_SLOTS: usize = runtime::TRANSMITTER_SLOTS;
/// The transmitter's menu: upstream's `WirelessTransmitterContainerMenu` shows
/// the four upgrade slots beside the player's inventory. The pin's vanilla
/// menus have no four-slot type, so the package declares its own (API 85).
const TRANSMITTER_MENU: &str = "refinedstorage:wireless_transmitter";
/// A machine's filter entries: upstream's `ResourceContainerImpl.createForFilter`
/// makes a nine-slot container (`AbstractSimpleFilterContainerMenu.addSlots`
/// puts them first).
const FILTER_SLOTS: usize = runtime::MACHINE_FILTERS;
/// A machine's upgrade slots: upstream's `UpgradeContainer` default size (4).
const MACHINE_UPGRADES: usize = runtime::MACHINE_UPGRADES;
/// A machine's menu slots: the nine filter entries, then the four upgrades
/// (upstream's `ImporterContainerMenu`/`ExporterContainerMenu` order).
const MACHINE_SLOTS: usize = FILTER_SLOTS + MACHINE_UPGRADES;
/// The importer's and exporter's menus (the package's own content menu types).
const IMPORTER_MENU: &str = "refinedstorage:importer";
const EXPORTER_MENU: &str = "refinedstorage:exporter";
/// The interface's filter row and buffer row are eighteen slots, which the
/// pin's generic 9x2 menu shows (upstream's `InterfaceContainerMenu` has the
/// same two rows of nine).
const INTERFACE_MENU: &str = "minecraft:generic_9x2";
/// The interface's buffer slots in its block container: the first nine are the
/// filter entries (the row an external hopper must not reach), the next nine
/// the exported resources the whole `ITEMS` container exposes.
const INTERFACE_FILTER_SLOTS: usize = runtime::INTERFACE_SLOTS;
const INTERFACE_SLOTS: usize = runtime::INTERFACE_SLOTS * 2;

/// The saved compound key the grid's view marks live under.
const VIEW_KEY: &str = "RefinedStorageView";

/// The relay's pass-storage property. Upstream keeps this in NBT (`passstorage`)
/// behind a GUI side button the pin cannot draw; the port carries it as a block
/// state property that `/refinedstorage relay <pos> [on|off]` sets. The default
/// is on, so a placed relay passes storage without configuration.
const RELAY_STORAGE_PROPERTY: &str = "pass_storage";

/// The saved compound key a broken machine's slots travel under on its item
/// (slice 10): the item's `minecraft:block_entity_data` carries them, and the
/// key is this port's own, never vanilla's `Items` — the engine spills a mod
/// container's `Items` on removal, so carrying them again would duplicate them.
const CONTENTS_KEY: &str = "RefinedStorageContents";

/// Vanilla's block-entity data component, the one `BlockItem` applies on
/// placement (for a mod type id the engine's `canonical()` answers `None`, so
/// this port's `on_block_placed_by` restores the slots itself).
const BLOCK_ENTITY_DATA: &str = "minecraft:block_entity_data";

/// How long a broken machine's pending carry waits for its own drop, in server
/// ticks. The break's `block_drops` is the same call, so one tick would do; a
/// small window keeps an op's queued break from inheriting nothing.
const CARRY_TTL: u64 = 4;

/// The saved compound key a controller's buffer lives under: the key the game's
/// `block_energy` handler keeps the amount in (`ModEnergyBuffer`: "the amount is
/// not here: it lives in the entity's saved compound, under `energy`").
const ENERGY_KEY: &str = "energy";

/// A disk cache key: the dimension, the drive's position and its slot.
type DiskKey = (String, [i32; 3], usize);

/// The registry keys the glue compares loaded blocks against. `ItemKey` and
/// `BlockKey` only name themselves through a host, so the port asks for them
/// once, at registration, and compares the handles afterwards.
#[derive(Clone, Copy, Debug)]
struct Keys {
    controller: BlockKey,
    cable: BlockKey,
    disk_drive: BlockKey,
    grid: BlockKey,
    transmitter: BlockKey,
    importer: BlockKey,
    exporter: BlockKey,
    external_storage: BlockKey,
    interface: BlockKey,
    relay: BlockKey,
    detector: BlockKey,
    monitor: BlockKey,
    /// The four fixed-capacity storage blocks and the creative one (slice 18).
    storage_blocks: [BlockKey; 5],
    /// The five blocks' items, whose component carries their storage.
    storage_block_items: [ItemKey; 5],
    /// The 15 dyed grids (slice 31): the same grid, one per colour, so each
    /// needs its own key for the kind lookup, the block-entity type and its
    /// 54-slot menu.
    dyed_grids: [BlockKey; 15],
    /// The 15 dyed cables (slice 34) with their dye: the same cable, and the
    /// dye its connection rule reads (a dyed cable joins only its own colour or
    /// the default one).
    dyed_cables: [(BlockKey, &'static str); 15],
    /// The 15 dyed controllers (slice 35): the same controller, one per colour,
    /// each its own block for the block-entity type and the energy buffer.
    dyed_controllers: [BlockKey; 15],
    /// The 15 dyed detectors (slice 36): the same detector, one per colour,
    /// each its own block for the block-entity type and the `powered` state.
    dyed_detectors: [BlockKey; 15],
    /// The 15 dyed crafting grids and 15 dyed pattern grids (slice 32): the
    /// same two menus, one per colour, each with its own matrix container.
    dyed_crafting_grids: [BlockKey; 15],
    dyed_pattern_grids: [BlockKey; 15],
    /// The five storage disk items, upstream's `ItemStorageVariant`. Which one a
    /// stack is decides its capacity (`runtime::disk_capacity`); a drive takes
    /// any of them.
    disks: [ItemKey; 5],
    wireless_grid: ItemKey,
    portable_grid: BlockKey,
    portable_grid_item: ItemKey,
    crafting_grid: BlockKey,
    crafting_grid_item: ItemKey,
    pattern_grid: BlockKey,
    pattern_grid_item: ItemKey,
    pattern_item: ItemKey,
    range_upgrade: ItemKey,
    creative_range_upgrade: ItemKey,
    speed_upgrade: ItemKey,
    stack_upgrade: ItemKey,
    /// The three blocks whose own slots travel on their item (slice 10).
    importer_item: ItemKey,
    exporter_item: ItemKey,
    transmitter_item: ItemKey,
}

impl Keys {
    /// The network kind of a loaded block, none when it is not one of the
    /// seven.
    fn kind_of(self, block: BlockKey) -> Option<Kind> {
        [
            (self.controller, Kind::Controller),
            (self.cable, Kind::Cable),
            (self.disk_drive, Kind::DiskDrive),
            (self.grid, Kind::Grid),
            (self.transmitter, Kind::WirelessTransmitter),
            (self.importer, Kind::Importer),
            (self.exporter, Kind::Exporter),
            (self.external_storage, Kind::ExternalStorage),
            (self.interface, Kind::Interface),
            (self.relay, Kind::Relay),
            (self.detector, Kind::Detector),
            (self.monitor, Kind::StorageMonitor),
            (self.portable_grid, Kind::PortableGrid),
            (self.crafting_grid, Kind::CraftingGrid),
            (self.pattern_grid, Kind::PatternGrid),
        ]
        .into_iter()
        .find_map(|(key, kind)| (key == block).then_some(kind))
        .or_else(|| {
            self.dyed_controllers
                .contains(&block)
                .then_some(Kind::Controller)
        })
        .or_else(|| {
            self.dyed_detectors
                .contains(&block)
                .then_some(Kind::Detector)
        })
        .or_else(|| {
            self.dyed_cables
                .iter()
                .any(|(key, _)| *key == block)
                .then_some(Kind::Cable)
        })
        .or_else(|| self.dyed_grids.contains(&block).then_some(Kind::Grid))
        .or_else(|| {
            self.dyed_crafting_grids
                .contains(&block)
                .then_some(Kind::CraftingGrid)
        })
        .or_else(|| {
            self.dyed_pattern_grids
                .contains(&block)
                .then_some(Kind::PatternGrid)
        })
        .or_else(|| {
            self.storage_blocks
                .contains(&block)
                .then_some(Kind::StorageBlock)
        })
    }

    /// The kind whose item `item` is, for the three that carry their slots.
    fn kind_of_item(self, item: ItemKey) -> Option<Kind> {
        [
            (self.importer_item, Kind::Importer),
            (self.exporter_item, Kind::Exporter),
            (self.transmitter_item, Kind::WirelessTransmitter),
            (self.portable_grid_item, Kind::PortableGrid),
        ]
        .into_iter()
        .find_map(|(key, kind)| (key == item).then_some(kind))
        .or_else(|| {
            self.storage_block_items
                .contains(&item)
                .then_some(Kind::StorageBlock)
        })
    }

    /// The item the block of `kind` drops as.
    fn item_of(self, kind: Kind) -> Option<ItemKey> {
        match kind {
            Kind::Importer => Some(self.importer_item),
            Kind::Exporter => Some(self.exporter_item),
            Kind::WirelessTransmitter => Some(self.transmitter_item),
            Kind::PortableGrid => Some(self.portable_grid_item),
            Kind::Controller
            | Kind::Cable
            | Kind::DiskDrive
            | Kind::Grid
            | Kind::ExternalStorage
            | Kind::Interface
            | Kind::Relay
            | Kind::Detector
            | Kind::StorageMonitor
            | Kind::CraftingGrid
            | Kind::PatternGrid
            // A storage block's contents ride on its item through the storage
            // component, not through the machine-slots carry path.
            | Kind::StorageBlock => None,
        }
    }
}

static KEYS: OnceLock<Keys> = OnceLock::new();

fn keys() -> Keys {
    *KEYS.get().expect("registration runs before every hook")
}

// --- registration ----------------------------------------------------------

/// Declare the block-entity type, attach the network Part to it, declare the
/// drive's and the grid's block containers, and request the disk item.
pub(crate) fn register(registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
    let keys = Keys {
        controller: registrar.block_key(CONTROLLER),
        cable: registrar.block_key(CABLE),
        disk_drive: registrar.block_key(DISK_DRIVE),
        grid: registrar.block_key(GRID),
        transmitter: registrar.block_key(TRANSMITTER),
        importer: registrar.block_key(IMPORTER),
        exporter: registrar.block_key(EXPORTER),
        external_storage: registrar.block_key(EXTERNAL_STORAGE),
        interface: registrar.block_key(INTERFACE),
        relay: registrar.block_key(RELAY),
        detector: registrar.block_key(DETECTOR),
        monitor: registrar.block_key(MONITOR),
        storage_blocks: STORAGE_BLOCKS.map(|id| registrar.block_key(id)),
        storage_block_items: STORAGE_BLOCKS.map(|id| registrar.item_key(id)),
        dyed_grids: runtime::DYED_GRIDS.map(|id| registrar.block_key(id)),
        dyed_cables: runtime::DYED_CABLES.map(|(id, color)| (registrar.block_key(id), color)),
        dyed_controllers: runtime::DYED_CONTROLLERS.map(|id| registrar.block_key(id)),
        dyed_detectors: runtime::DYED_DETECTORS.map(|id| registrar.block_key(id)),
        dyed_crafting_grids: runtime::DYED_CRAFTING_GRIDS.map(|id| registrar.block_key(id)),
        dyed_pattern_grids: runtime::DYED_PATTERN_GRIDS.map(|id| registrar.block_key(id)),
        disks: [
            registrar.item_key(DISK),
            registrar.item_key(DISK_4K),
            registrar.item_key(DISK_16K),
            registrar.item_key(DISK_64K),
            registrar.item_key(DISK_CREATIVE),
        ],
        wireless_grid: registrar.item_key(WIRELESS_GRID),
        portable_grid: registrar.block_key(PORTABLE_GRID),
        portable_grid_item: registrar.item_key(PORTABLE_GRID),
        crafting_grid: registrar.block_key(CRAFTING_GRID),
        crafting_grid_item: registrar.item_key(CRAFTING_GRID),
        pattern_grid: registrar.block_key(PATTERN_GRID),
        pattern_grid_item: registrar.item_key(PATTERN_GRID),
        pattern_item: registrar.item_key(PATTERN_ITEM),
        range_upgrade: registrar.item_key(RANGE_UPGRADE),
        creative_range_upgrade: registrar.item_key(CREATIVE_RANGE_UPGRADE),
        speed_upgrade: registrar.item_key(SPEED_UPGRADE),
        stack_upgrade: registrar.item_key(STACK_UPGRADE),
        importer_item: registrar.item_key(IMPORTER),
        exporter_item: registrar.item_key(EXPORTER),
        transmitter_item: registrar.item_key(TRANSMITTER),
    };
    let _ = KEYS.set(keys);
    registrar.item_part(keys.wireless_grid, WirelessGrid);
    registrar.item_part(keys.portable_grid_item, PortableGrid);
    // The three blocks that keep their own slots on their item: a placed
    // machine takes back what its item carried (`BlockItemExtension
    // .onBlockPlacedBy`, here because the engine merges `block_entity_data`
    // only through `canonical()`, which answers `None` for a mod type id).
    for item in [
        keys.importer_item,
        keys.exporter_item,
        keys.transmitter_item,
    ] {
        registrar.item_part(item, CarriedContents);
    }
    // A storage block's item carries the block's storage component back to the
    // placed block entity (`AbstractStorageContainerBlockItem`), the same
    // placement moment the machines use for their slots.
    for item in keys.storage_block_items {
        registrar.item_part(item, CarriedContents);
    }
    // The wireless grid's own energy buffer (slice 9): upstream's item is an
    // `ItemEnergyStorage` of `WIRELESS_GRID_CAPACITY`, charged 5 FE per open,
    // insert and extract. The buffer is the item's `refinedstorage:energy`
    // component, answered through the item energy capability (NeoForge's
    // `Capabilities.Energy.ITEM`), so an FE charger fills the same buffer the
    // port's own charges drain.
    registrar.item_capability(&ITEM_ENERGY, WIRELESS_GRID, |_, place| {
        Some(Box::new(GridBattery(
            place.clone(),
            runtime::WIRELESS_GRID_CAPACITY,
        )))
    });
    registrar.item_capability(&ITEM_ENERGY, PORTABLE_GRID, |_, place| {
        Some(Box::new(GridBattery(
            place.clone(),
            runtime::PORTABLE_GRID_CAPACITY,
        )))
    });
    registrar.menu_part(TRANSMITTER_MENU, Upgrades);
    registrar.menu_part(IMPORTER_MENU, MachineSlots);
    registrar.menu_part(EXPORTER_MENU, MachineSlots);
    registrar.menu_part(DETECTOR_MENU, DetectorFilter);
    // The in-place disk upgrade's crafting kind (slice 12): a smaller disk plus
    // the bigger tier's storage part. Registering it here reads the three
    // `refinedstorage:storage_disk_upgrade` files as this mod's recipes instead
    // of refusing them as an unknown type — the ids a grid may name are
    // resolved once, because a craft-time match takes no host.
    let mut upgrade_keys = Vec::with_capacity(runtime::STORAGE_VARIANTS.len() * 2);
    for variant in runtime::STORAGE_VARIANTS {
        upgrade_keys.push((variant.disk, registrar.item_key(variant.disk)));
        upgrade_keys.push((variant.part, registrar.item_key(variant.part)));
    }
    registrar.register_crafting_recipe_serializer(UPGRADE_KIND, UpgradeKind { keys: upgrade_keys });
    let mut be_blocks = vec![
        CONTROLLER,
        CABLE,
        DISK_DRIVE,
        GRID,
        TRANSMITTER,
        IMPORTER,
        EXPORTER,
        EXTERNAL_STORAGE,
        INTERFACE,
        RELAY,
        DETECTOR,
        MONITOR,
        STORAGE_BLOCKS[0],
        STORAGE_BLOCKS[1],
        STORAGE_BLOCKS[2],
        STORAGE_BLOCKS[3],
        STORAGE_BLOCKS[4],
        PORTABLE_GRID,
        CRAFTING_GRID,
        PATTERN_GRID,
    ];
    be_blocks.extend(runtime::DYED_GRIDS);
    be_blocks.extend(runtime::DYED_CABLES.map(|(id, _)| id));
    be_blocks.extend(runtime::DYED_CONTROLLERS);
    be_blocks.extend(runtime::DYED_DETECTORS);
    be_blocks.extend(runtime::DYED_CRAFTING_GRIDS);
    be_blocks.extend(runtime::DYED_PATTERN_GRIDS);
    let kind = registrar
        .block_entity_type(BE_TYPE)
        .blocks(&be_blocks)
        .build();
    registrar
        .block_entity_part(&kind, Network)
        .expect("one Part per block-entity type");
    // The base grid and every dyed one share the 9x6 view and its menu.
    let mut view_menus = vec![
        (keys.disk_drive, DRIVE_SLOTS, DRIVE_MENU),
        (keys.grid, GRID_SLOTS, GRID_MENU),
    ];
    view_menus.extend(keys.dyed_grids.map(|block| (block, GRID_SLOTS, GRID_MENU)));
    for (block, slots, menu) in view_menus {
        let all: Vec<usize> = (0..slots).collect();
        // `..Default::default()` keeps a field a later game build adds from
        // breaking this literal (`cargo horizon-mod check` asks for it).
        let container = ModContainer {
            slots,
            // No hopper reaches a grid's view or a drive's disk slots:
            // neither is a container upstream.
            faces: [
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ],
            // The menu's clicks may put items into every slot (a deposit into
            // the grid, a disk into the drive) and take them out.
            inputs: all.clone(),
            outputs: all,
            menu: Some(menu.to_owned()),
            ..ModContainer::default()
        };
        registrar.block_container(&block, container);
    }
    // The machines' filter entries and upgrade slots (upstream's nine-slot
    // filter container then its four-slot upgrade container).
    let machine_slots: Vec<usize> = (0..MACHINE_SLOTS).collect();
    for (block, menu) in [
        (keys.importer, IMPORTER_MENU),
        (keys.exporter, EXPORTER_MENU),
    ] {
        let container = ModContainer {
            slots: MACHINE_SLOTS,
            // No hopper reaches a machine's filter or upgrade slots upstream:
            // they are the menu's, and the machine's own work is its tick.
            faces: [
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ],
            inputs: machine_slots.clone(),
            outputs: machine_slots.clone(),
            menu: Some(menu.to_owned()),
            ..ModContainer::default()
        };
        registrar.block_container(&block, container);
    }
    // The interface (slice 15): nine filter entries, then nine intermediate
    // storage slots. Upstream exposes only the exported-resources container as
    // `ITEMS` (`ModInitializer` registers an `InvWrapper` over
    // `getExportedResourcesAsContainer()` on every side, `side` ignored), so a
    // hopper reaches the buffer row on all six faces and never the filter row.
    // The artefact has no `facing` state (`InterfaceBlock extends
    // AbstractBaseBlock`), which the port records as `blocked(no-interface-facing)`.
    let all: Vec<usize> = (0..INTERFACE_SLOTS).collect();
    let buffer: Vec<usize> = (INTERFACE_FILTER_SLOTS..INTERFACE_SLOTS).collect();
    let container = ModContainer {
        slots: INTERFACE_SLOTS,
        faces: [
            buffer.clone(),
            buffer.clone(),
            buffer.clone(),
            buffer.clone(),
            buffer.clone(),
            buffer.clone(),
        ],
        inputs: all.clone(),
        outputs: all,
        menu: Some(INTERFACE_MENU.to_owned()),
        ..ModContainer::default()
    };
    registrar.block_container(&keys.interface, container);
    // The transmitter's four upgrade slots (upstream `UpgradeContainer`,
    // `WirelessTransmitterBlockEntity`) and the menu that shows them.
    let upgrades: Vec<usize> = (0..TRANSMITTER_SLOTS).collect();
    let container = ModContainer {
        slots: TRANSMITTER_SLOTS,
        // No hopper reaches a transmitter's upgrade slots upstream: they are
        // the menu's, not a container's faces.
        faces: [
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ],
        inputs: upgrades.clone(),
        outputs: upgrades,
        menu: Some(TRANSMITTER_MENU.to_owned()),
        ..ModContainer::default()
    };
    registrar.block_container(&keys.transmitter, container);
    // The detector's one filter slot (slice 39): upstream's
    // `DetectorBlockEntity` builds `ResourceContainerImpl.createForFilter(1)`
    // and `DetectorContainerMenu` shows it. Every detector has it, the base
    // colour and the fifteen dyed ones (one block entity type).
    for block in std::iter::once(keys.detector).chain(keys.dyed_detectors) {
        let filter = vec![0];
        let container = ModContainer {
            slots: 1,
            // No hopper reaches a detector's filter slot upstream: it is the
            // menu's, and the detector's own work is its tick.
            faces: [
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ],
            inputs: filter.clone(),
            outputs: filter,
            menu: Some(DETECTOR_MENU.to_owned()),
            ..ModContainer::default()
        };
        registrar.block_container(&block, container);
    }

    // The controller's energy buffer (slice 8): the game's own FE handler on the
    // block (`Registrar::block_energy`, NeoForge's `SimpleEnergyHandler`), whose
    // amount lives in the block entity's compound under `energy`, so an FE
    // cable fills the same buffer the network draws from. Upstream's
    // `ControllerBlockEntity` is a `TransferableBlockEntityEnergy` with
    // `CONTROLLER_CAPACITY` 1000 and the same six faces. Every controller block
    // gets it, the base and the fifteen dyed ones (slice 35): they are one
    // block-entity type, so a white controller holds and pays what the base does.
    for block in std::iter::once(keys.controller).chain(keys.dyed_controllers) {
        let buffer = ModEnergyBuffer {
            capacity: runtime::CONTROLLER_CAPACITY as i32,
            max_insert: runtime::CONTROLLER_CAPACITY as i32,
            max_extract: runtime::CONTROLLER_CAPACITY as i32,
            insert_faces: [true; 6],
            extract_faces: [true; 6],
            ..ModEnergyBuffer::default()
        };
        registrar.block_energy(&block, buffer);
    }
    // The portable grid's own buffer (slice 26): upstream's
    // `AbstractPortableGridBlockEntity` is a `TransferableBlockEntityEnergy`
    // of `PORTABLE_GRID_CAPACITY`, charged 5 FE per open, insert and extract.
    let portable = ModEnergyBuffer {
        capacity: runtime::PORTABLE_GRID_CAPACITY as i32,
        max_insert: runtime::PORTABLE_GRID_CAPACITY as i32,
        max_extract: runtime::PORTABLE_GRID_CAPACITY as i32,
        insert_faces: [true; 6],
        extract_faces: [true; 6],
        ..ModEnergyBuffer::default()
    };
    registrar.block_energy(&keys.portable_grid, portable);
    // The crafting and pattern grids' matrices (slices 27-29): the crafting
    // grid's nine, the pattern grid's thirty (the crafting matrix 0..8, the
    // result 9, the pattern input 10 and output 11, the processing input
    // 12..20 and the processing output 21..29), no face reaching them (they
    // are the menus' inventories, as upstream's matrices are) and no menu of
    // the block's own - the mod opens its 9x6 chest menu itself. The pattern
    // grid's result preview (slot 9) is never written.
    let mut matrix_containers = vec![
        (keys.crafting_grid, runtime::CRAFTING_MATRIX),
        (keys.pattern_grid, PATTERN_SLOTS),
    ];
    matrix_containers.extend(
        keys.dyed_crafting_grids
            .map(|block| (block, runtime::CRAFTING_MATRIX)),
    );
    matrix_containers.extend(keys.dyed_pattern_grids.map(|block| (block, PATTERN_SLOTS)));
    for (block, slots) in matrix_containers {
        let matrix: Vec<usize> = (0..slots).collect();
        let container = ModContainer {
            slots,
            faces: [
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ],
            inputs: matrix.clone(),
            outputs: matrix,
            menu: None,
            ..ModContainer::default()
        };
        registrar.block_container(&block, container);
    }
}

/// The transmitter's menu Part: its four upgrade slots take an upgrade item
/// and nothing else, one per slot, at most four range upgrades and one
/// creative one (upstream `UpgradeContainer.canPlaceItem` and the
/// `WIRELESS_TRANSMITTER` registrations: range `maxAmount` 4, creative 1).
///
/// Scoped to the menu's own container (`MenuContainer::Main`): the player
/// inventory's slots keep vanilla's rules, so a refusal here cannot cancel a
/// click on the player's side of the menu.
struct Upgrades;

#[mod_api::horizon_part]
impl MenuPart for Upgrades {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let keys = keys();
        let item = event.stack.item();
        let range = item == keys.range_upgrade;
        let creative = item == keys.creative_range_upgrade;
        if !range && !creative {
            event.may_place = false;
            return;
        }
        // One upgrade per slot, as `UpgradeContainer.getMaxStackSize` answers 1.
        event.max_stack = 1;
        let held = |what: ItemKey| {
            (0..TRANSMITTER_SLOTS)
                .filter(|slot| {
                    event
                        .context
                        .slot(MenuContainer::Main, *slot)
                        .is_some_and(|stack| stack.item() == what)
                })
                .count() as u32
        };
        if range && held(keys.range_upgrade) >= runtime::MAX_RANGE_UPGRADES {
            event.may_place = false;
        }
        if creative && held(keys.creative_range_upgrade) >= 1 {
            event.may_place = false;
        }
    }
}

/// An importer's or exporter's menu slots: the nine filter entries (any item,
/// one per slot) and the four upgrade slots (a speed or stack upgrade, one per
/// slot, at most four speed and one stack — upstream's
/// `UpgradeContainer.canPlaceItem` and its `IMPORTER`/`EXPORTER`
/// registrations).
///
/// Scoped to the menu's own container (`MenuContainer::Main`) and to the two
/// slot ranges, so a refusal on one slot cannot cancel a click on another: the
/// player inventory keeps vanilla's rules, and a diamond the upgrade slots
/// refuse still lands in a filter slot if that is where the click went.
struct MachineSlots;

#[mod_api::horizon_part]
impl MenuPart for MachineSlots {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        if event.slot < FILTER_SLOTS {
            // A filter entry names one resource with one item.
            event.max_stack = 1;
            return;
        }
        if event.slot >= MACHINE_SLOTS {
            event.may_place = false;
            return;
        }
        let keys = keys();
        let item = event.stack.item();
        let speed = item == keys.speed_upgrade;
        let stack = item == keys.stack_upgrade;
        if !speed && !stack {
            event.may_place = false;
            return;
        }
        // One upgrade per slot, as `UpgradeContainer.getMaxStackSize` answers 1.
        event.max_stack = 1;
        let held = |what: ItemKey| {
            (FILTER_SLOTS..MACHINE_SLOTS)
                .filter(|slot| {
                    event
                        .context
                        .slot(MenuContainer::Main, *slot)
                        .is_some_and(|held| held.item() == what)
                })
                .count() as u32
        };
        if speed && held(keys.speed_upgrade) >= runtime::MAX_SPEED_UPGRADES {
            event.may_place = false;
        }
        if stack && held(keys.stack_upgrade) >= runtime::MAX_STACK_UPGRADES {
            event.may_place = false;
        }
    }
}

/// The detector's filter slot: one item, the resource the detector compares
/// (upstream's `ResourceContainerImpl.createForFilter(1)`, whose stack size is
/// one). Scoped to the menu's own container, so the player inventory keeps
/// vanilla's rules.
struct DetectorFilter;

#[mod_api::horizon_part]
impl MenuPart for DetectorFilter {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main && event.slot == 0 {
            event.max_stack = 1;
        }
    }
}

/// The disk's, the wireless grid's and the battery's item components
/// (`component_types`, before content loads).
pub(crate) fn register_component_types(event: &mut mod_api::ComponentTypesEvent<'_>) {
    event.types.push(COMPONENT.to_owned());
    event.types.push(NETWORK_LOCATION.to_owned());
    event.types.push(ENERGY_COMPONENT.to_owned());
    event.types.push(PATTERN_COMPONENT.to_owned());
}

// --- one item as the network sees it --------------------------------------

/// One item on the network: the stack plus its canonical resource key,
/// resolved once where a host is at hand. Two stacks are one resource when
/// their item id, damage and components all agree.
#[derive(Clone, Debug, PartialEq)]
struct Net {
    stack: ItemStack,
    key: String,
}

impl Net {
    fn of(host: &dyn Host, stack: &ItemStack) -> Self {
        Net {
            key: resource_key(host, stack),
            stack: stack.clone(),
        }
    }

    fn stack(&self) -> &ItemStack {
        &self.stack
    }

    fn owned(self) -> ItemStack {
        self.stack
    }
}

impl Stored for Net {
    fn key(&self) -> String {
        self.key.clone()
    }

    fn count(&self) -> u32 {
        self.stack.count()
    }

    /// The same resource with another count. A stack cannot hold zero items
    /// (`ItemStack::set_count(0)` is an error and leaves the count alone), so a
    /// count of 0 is raised to 1 here: "nothing left over" is an `Option`, as
    /// [`runtime::insert`] answers it, never a clamped stack.
    fn with_count(&self, count: u32) -> Self {
        let mut stack = self.stack.clone();
        let _ = stack.set_count(count.max(1));
        Net {
            stack,
            key: self.key.clone(),
        }
    }
}

/// The identity of a resource: its item id, its damage and its components.
/// The component patch is an ordered `Compound`, so its debug form is stable
/// inside one session, which is all the in-memory network needs.
fn resource_key(host: &dyn Host, stack: &ItemStack) -> String {
    let id = stack.item().id(host);
    match stack.components() {
        Some(patch) => format!("{id}#{}#{:?}", stack.damage(), patch.as_nbt()),
        None => format!("{id}#{}#", stack.damage()),
    }
}

/// The names of the item tags a resource key's item is in: the game half of
/// the grid search's `#tag` term (`runtime::Query`). The key is
/// [`resource_key`]'s `id#damage#components`, so only its id part resolves.
/// Empty when the item or the tag service is unavailable.
fn item_tag_names(host: &dyn Host, key: &str) -> Vec<String> {
    let id = key.split('#').next().unwrap_or(key);
    let Some(item) = Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) else {
        return Vec::new();
    };
    let tags = host.tags();
    tags.item_tags(item)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|tag| tags.name(tag))
        .map(|name| name.to_string())
        .collect()
}

/// The five disk items in a drive's slots (upstream's `DiskInventory.isValid`
/// accepts every `StorageDiskItem`).
fn is_disk(stack: &ItemStack) -> bool {
    keys().disks.contains(&stack.item())
}

// --- the disk's item component --------------------------------------------

/// What a disk's item component saves: its capacity, the stacks it holds and
/// each stack's last change tick, in a `times` list parallel to `stacks` (a
/// disk saved before times were tracked has none, and reads them all as 0).
#[derive(Debug, PartialEq)]
struct SavedDisk {
    /// The capacity the item recorded. A component saved before slice 11 is a
    /// bare list of stacks and has none, so the disk's own item decides.
    capacity: Option<DiskCapacity>,
    stacks: Vec<Compound>,
    times: Vec<u64>,
}

/// The component that carries a storage disk's contents and capacity:
/// `{capacity, stacks, times}` in `refinedstorage:storage`, the compound
/// shape, or — for a disk saved by 0.2.10 — the bare list of stacks this port
/// wrote then.
struct StorageComponent;

impl Component for StorageComponent {
    type Value = SavedDisk;

    fn id(&self) -> &str {
        COMPONENT
    }

    fn decode(&self, value: &Tag) -> Option<SavedDisk> {
        match value {
            Tag::List(entries) => Some(SavedDisk {
                capacity: None,
                stacks: compounds(entries),
                times: Vec::new(),
            }),
            Tag::Compound(compound) => Some(SavedDisk {
                capacity: field(compound, "capacity").and_then(saved_capacity),
                stacks: match field(compound, "stacks") {
                    Some(Tag::List(entries)) => compounds(entries),
                    _ => Vec::new(),
                },
                times: match field(compound, "times") {
                    Some(Tag::List(entries)) => entries.iter().filter_map(saved_time).collect(),
                    _ => Vec::new(),
                },
            }),
            _ => None,
        }
    }

    fn encode(&self, value: SavedDisk) -> Tag {
        let capacity = value.capacity.map_or(0, DiskCapacity::saved);
        let stacks: Vec<Tag> = value.stacks.into_iter().map(Tag::Compound).collect();
        let times: Vec<Tag> = value
            .times
            .into_iter()
            .map(|time| Tag::Long(time as i64))
            .collect();
        Tag::Compound(Compound::from([
            ("capacity".into(), Tag::Long(capacity as i64)),
            ("stacks".into(), Tag::List(stacks)),
            ("times".into(), Tag::List(times)),
        ]))
    }
}

/// The encoded pattern's state on the pattern item: the runtime's stable
/// pattern text (`EncodedPattern::to_state`).
struct PatternComponent;

impl Component for PatternComponent {
    type Value = String;

    fn id(&self) -> &str {
        PATTERN_COMPONENT
    }

    fn decode(&self, value: &Tag) -> Option<String> {
        match value {
            Tag::String(state) => Some(state.to_string_lossy()),
            _ => None,
        }
    }

    fn encode(&self, value: String) -> Tag {
        Tag::String(value.as_str().into())
    }
}

/// The compounds of a saved list, skipping anything else.
fn compounds(entries: &[Tag]) -> Vec<Compound> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            Tag::Compound(compound) => Some(compound.clone()),
            _ => None,
        })
        .collect()
}

/// A saved capacity number: the item count, or the creative disk's `0` marker.
fn saved_capacity(tag: &Tag) -> Option<DiskCapacity> {
    let saved = match tag {
        Tag::Byte(byte) => u64::try_from(*byte).ok()?,
        Tag::Short(short) => u64::try_from(*short).ok()?,
        Tag::Int(int) => u64::try_from(*int).ok()?,
        Tag::Long(long) => u64::try_from(*long).ok()?,
        _ => return None,
    };
    Some(DiskCapacity::from_saved(saved))
}

/// A saved modification time: a non-negative tick (a disk without times has
/// none).
fn saved_time(tag: &Tag) -> Option<u64> {
    match tag {
        Tag::Byte(time) => u64::try_from(*time).ok(),
        Tag::Short(time) => u64::try_from(*time).ok(),
        Tag::Int(time) => u64::try_from(*time).ok(),
        Tag::Long(time) => u64::try_from(*time).ok(),
        _ => None,
    }
}

/// The saved stacks and their times, paired by saved index: a stack that does
/// not decode is dropped with its time, never shifting the rest.
fn stored_with_times(
    host: &dyn Host,
    stacks: &[Compound],
    times: &[u64],
) -> (Vec<Net>, Vec<(String, u64)>) {
    let mut stored = Vec::new();
    let mut stamped = Vec::new();
    for (index, entry) in stacks.iter().enumerate() {
        let Some(stack) = ItemStack::from_nbt(host, entry) else {
            continue;
        };
        let net = Net::of(host, &stack);
        stamped.push((net.key(), times.get(index).copied().unwrap_or(0)));
        stored.push(net);
    }
    (stored, stamped)
}

/// A disk item's capacity and contents. The capacity is the item's own
/// (upstream's `ItemStorageVariant`, which is what decides a disk's size), cut
/// to what the component records when it records less; an item with no
/// component is an empty disk (a freshly made or creative-given one).
fn read_disk(host: &dyn Host, stack: &ItemStack) -> Disk<Net> {
    let item = disk_capacity(&stack.item().id(host)).unwrap_or(DiskCapacity::Items(CAPACITY_1K));
    let saved = stack.get(&StorageComponent);
    let capacity = match &saved {
        Some(saved) => match saved.capacity {
            Some(said) => item.clamp(said),
            None => item,
        },
        None => item,
    };
    let mut disk = match capacity {
        DiskCapacity::Items(items) => Disk::new(items),
        DiskCapacity::Unlimited => Disk::unlimited(),
    };
    if let Some(saved) = saved {
        let (stored, times) = stored_with_times(host, &saved.stacks, &saved.times);
        disk.set_entries(stored);
        disk.set_times(times);
    }
    disk
}

/// A disk's saved stacks and their times, parallel lists: a stack that cannot
/// be saved is dropped with its time, never shifting the rest.
fn saved_stacks(host: &dyn Host, disk: &Disk<Net>) -> (Vec<Compound>, Vec<u64>) {
    let mut stacks: Vec<Compound> = Vec::new();
    let mut times: Vec<u64> = Vec::new();
    for entry in disk.entries() {
        if let Some(saved) = entry.stack().to_nbt(host) {
            stacks.push(saved);
            times.push(disk.time(&entry.key()));
        }
    }
    (stacks, times)
}

/// Write a disk's contents, capacity and times into its item component (an
/// empty disk loses the component rather than keeping an empty list; its item
/// still names its capacity).
fn write_disk(host: &dyn Host, stack: &mut ItemStack, disk: &Disk<Net>) {
    if disk.entries().is_empty() {
        stack.remove(&StorageComponent);
        return;
    }
    let (stacks, times) = saved_stacks(host, disk);
    let _ = stack.set(
        &StorageComponent,
        SavedDisk {
            capacity: Some(disk.capacity()),
            stacks,
            times,
        },
    );
}

/// Stamp a disk list with the level's game time before it is mutated: the tick
/// a resource's change is recorded at. It is the persistent world clock (not
/// this session's tick count), so a time saved yesterday still orders before
/// one saved today.
fn stamp(host: &dyn Host, disks: &mut [Disk<Net>]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(now) = level.game_time(host) else {
        return;
    };
    let now = u64::try_from(now).unwrap_or(0);
    for disk in disks {
        disk.set_clock(now);
    }
}

// --- the storage block (slice 17) ------------------------------------------

/// The saved-data key holding a storage block's own storage. Upstream keeps it
/// in a world-level `StorageRepository` by UUID (`StorageBlockBlockEntity.sid`);
/// the port's stand-in is the block entity's own compound, which the API can
/// write transactionally through `BlockEntityRef::merge_data`.
const STORAGE_BLOCK_KEY: &str = "RefinedStorageStorage";
/// The saved-data key holding a storage block's modification times, parallel
/// to [`STORAGE_BLOCK_KEY`]'s stacks (a block saved before times has none).
const STORAGE_BLOCK_TIMES_KEY: &str = "RefinedStorageStorageTimes";

/// The saved-data key holding a storage block's filter (upstream's filter
/// container, saved by `FilterWithFuzzyMode` as `rf`): a string list of
/// resource ids. The pin has no filter widget, so this is the write route (the
/// detector's saved-compound shape), read on every storage access.
const STORAGE_FILTER_KEY: &str = "StorageFilter";
/// The saved-data key holding the filter's mode (upstream's `fim` int,
/// `FilterModeSettings`): this port saves `allow`/`block` strings, as the
/// detector saves its mode. Missing means upstream's default (`block`).
const STORAGE_FILTER_MODE_KEY: &str = "StorageFilterMode";
/// The saved-data keys of a storage block's configuration, upstream's own
/// (`StorageConfigurationContainerImpl`): `am` access mode int
/// (`AccessModeSettings`), `ve` void excess, `pri`/`epri` insert/extract
/// priorities, and `fm` for the filter's fuzzy mode (`FilterWithFuzzyMode`).
const STORAGE_ACCESS_KEY: &str = "am";
const STORAGE_VOID_EXCESS_KEY: &str = "ve";
const STORAGE_INSERT_PRIORITY_KEY: &str = "pri";
const STORAGE_EXTRACT_PRIORITY_KEY: &str = "epri";
const STORAGE_FUZZY_KEY: &str = "fm";
/// Every network block's redstone mode: upstream `RedstoneModeSettings`'s
/// saved int on the block entity (`rm`: 0 IGNORE, 1 HIGH, 2 LOW) - the drive's
/// and the grid's alike.
const REDSTONE_MODE_KEY: &str = "rm";

/// One storage block in a network, read from its block entity's saved data.
/// Its capacity is fixed by the block's tier, never by a component the player
/// can doctor (upstream `ItemStorageBlockProvider.createStorage`).
struct LiveStorageBlock {
    pos: [i32; 3],
    disk: Disk<Net>,
}

/// A storage block's saved filter (upstream's filter container plus mode, saved
/// as `rf`/`fm`/`fim` by `FilterWithFuzzyMode` and the configuration container):
/// a string list under [`STORAGE_FILTER_KEY`], at most
/// [`runtime::STORAGE_FILTER_ENTRIES`], read under [`STORAGE_FILTER_MODE_KEY`]. A
/// missing list and mode are upstream's default (block nothing). Read from the
/// block entity every time the storage is, so a filter written after the disk
/// cache was filled applies at once.
fn storage_filter_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> StorageFilter {
    let Some(entity) = host.block_entity(level, pos) else {
        return StorageFilter::default();
    };
    let Some(data) = entity.data(host) else {
        return StorageFilter::default();
    };
    storage_filter_of(&data)
}

/// The filter entries and mode in a block's saved compound (the storage
/// block's and the drive's alike): a missing list and mode are upstream's
/// default (block nothing).
fn storage_filter_of(data: &Compound) -> StorageFilter {
    let entries = match field(data, STORAGE_FILTER_KEY) {
        Some(Tag::List(entries)) => entries
            .iter()
            .filter_map(|entry| match entry {
                Tag::String(id) => Some(id.to_string_lossy()),
                _ => None,
            })
            .take(runtime::STORAGE_FILTER_ENTRIES)
            .collect(),
        _ => Vec::new(),
    };
    let mode = match field(data, STORAGE_FILTER_MODE_KEY) {
        Some(Tag::String(name)) => {
            StorageFilterMode::from_name(&name.to_string_lossy()).unwrap_or_default()
        }
        _ => StorageFilterMode::default(),
    };
    StorageFilter::new(entries, mode)
}

/// One storage block's saved configuration, read where the block lies: the
/// access mode, void excess, both priorities, the filter's fuzzy mode and the
/// redstone mode upstream keeps on every network block entity.
fn storage_block_config_at(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
) -> runtime::StorageBlockConfig {
    let Some(entity) = host.block_entity(level, pos) else {
        return runtime::StorageBlockConfig::default();
    };
    let Some(data) = entity.data(host) else {
        return runtime::StorageBlockConfig::default();
    };
    storage_block_config_of(&data)
}

/// A storage block's configuration in one compound: its storage settings and
/// the `rm` redstone int the drive and the grid read.
fn storage_block_config_of(data: &Compound) -> runtime::StorageBlockConfig {
    runtime::StorageBlockConfig {
        storage: storage_config_of(data),
        redstone: redstone_mode_of(data),
    }
}

/// The configuration in a storage block's saved compound. A missing key is
/// upstream's default; the extract priority falls back to the insert one, as
/// upstream's load does for a block saved before the two were split.
fn storage_config_of(data: &Compound) -> runtime::StorageConfig {
    let access = match field(data, STORAGE_ACCESS_KEY) {
        Some(Tag::Int(value)) => runtime::AccessMode::from_saved(*value),
        _ => runtime::AccessMode::default(),
    };
    let flag = |name: &str| matches!(field(data, name), Some(Tag::Byte(1)));
    let insert_priority = match field(data, STORAGE_INSERT_PRIORITY_KEY) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    let extract_priority = match field(data, STORAGE_EXTRACT_PRIORITY_KEY) {
        Some(Tag::Int(value)) => *value,
        _ => insert_priority,
    };
    runtime::StorageConfig {
        access,
        void_excess: flag(STORAGE_VOID_EXCESS_KEY),
        insert_priority,
        extract_priority,
        fuzzy: flag(STORAGE_FUZZY_KEY),
    }
}

/// The configuration as one readout line fragment (the storage block's info
/// line and the `/refinedstorage storage` reply).
fn storage_config_text(config: &runtime::StorageConfig) -> String {
    let on_off = |value: bool| if value { "on" } else { "off" };
    format!(
        "access {}, void {}, priority insert {} extract {}, fuzzy {}",
        config.access.as_str(),
        on_off(config.void_excess),
        config.insert_priority,
        config.extract_priority,
        on_off(config.fuzzy),
    )
}

/// The storage block's whole configuration as one readout line fragment: the
/// storage settings, then the redstone mode that gates the block.
fn storage_block_config_text(config: &runtime::StorageBlockConfig) -> String {
    format!(
        "{}, redstone {}",
        storage_config_text(&config.storage),
        config.redstone.as_str()
    )
}

/// A drive's own configuration line fragment (the `/refinedstorage drive`
/// reply): the settings that command reads and writes, and the filter entries
/// it holds (appended last so an older assertion's substring still matches).
fn drive_config_text(config: &runtime::DriveConfig) -> String {
    let on_off = |value: bool| if value { "on" } else { "off" };
    format!(
        "access {}, void {}, priority insert {} extract {}, filter {}, fuzzy {}, entries [{}], \
         redstone {}",
        config.config.access.as_str(),
        on_off(config.config.void_excess),
        config.config.insert_priority,
        config.config.extract_priority,
        config.filter.mode().as_str(),
        on_off(config.config.fuzzy),
        config.filter.entries().join(", "),
        config.redstone.as_str(),
    )
}

/// One drive's saved configuration, read from a loaded block entity: the
/// storage settings under upstream's `am`/`ve`/`pri`/`epri`/`fm` and the filter
/// entries under this port's storage filter keys (the same vocabulary the
/// storage block's configuration uses).
fn drive_config_of(host: &dyn Host, entity: BlockEntityRef) -> runtime::DriveConfig {
    let Some(data) = entity.data(host) else {
        return runtime::DriveConfig::default();
    };
    drive_config_from(&data)
}

/// A drive's saved configuration in one compound: the storage settings, the
/// filter and the redstone mode (the drive's tick reads it from its own saved
/// data, where a block entity is out of the world during its tick).
fn drive_config_from(data: &Compound) -> runtime::DriveConfig {
    runtime::DriveConfig {
        config: storage_config_of(data),
        filter: storage_filter_of(data),
        redstone: redstone_mode_of(data),
    }
}

/// A network block's redstone mode from its saved int: a missing or unknown
/// value is IGNORE, upstream's fresh-block default (and its switch's fallback).
fn redstone_mode_of(data: &Compound) -> runtime::RedstoneMode {
    match field(data, REDSTONE_MODE_KEY) {
        Some(Tag::Int(value)) => runtime::RedstoneMode::from_saved(*value),
        _ => runtime::RedstoneMode::default(),
    }
}

/// One drive's saved configuration, read where the block lies.
fn drive_config_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> runtime::DriveConfig {
    host.block_entity(level, pos)
        .map(|entity| drive_config_of(host, entity))
        .unwrap_or_default()
}

/// A grid's saved configuration in one compound: upstream keeps the redstone
/// mode on every network block entity, so the grid's is the same `rm` int the
/// drive reads.
fn grid_config_from(data: &Compound) -> runtime::GridConfig {
    runtime::GridConfig {
        redstone: redstone_mode_of(data),
    }
}

/// The saved payload of a grid's configuration write: upstream's `rm` int.
fn grid_config_data(config: &runtime::GridConfig) -> Compound {
    let mut payload = Compound::new();
    payload.insert(REDSTONE_MODE_KEY.into(), Tag::Int(config.redstone.saved()));
    payload
}

/// One grid's saved configuration, read where the block lies.
fn grid_config_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> runtime::GridConfig {
    host.block_entity(level, pos)
        .and_then(|entity| entity.data(host))
        .map(|data| grid_config_from(&data))
        .unwrap_or_default()
}

/// The four-tier storage of `net`, read where the blocks lie. Unlike a drive's
/// disks there is no tick cache: a storage block's data is written back by the
/// transaction that moved the items, so a grid and a machine always read the
/// same value.
fn live_blocks(
    host: &dyn Host,
    level: LevelRef,
    net: &runtime::Network,
    dimension: &str,
) -> Vec<LiveStorageBlock> {
    let mut out = Vec::new();
    for pos in net.of_kind(Kind::StorageBlock) {
        let Some(tier) = storage_tier_at(host, level, pos) else {
            continue;
        };
        let capacity = runtime::storage_block_disk_capacity(STORAGE_BLOCKS[tier])
            .expect("every storage block id has a capacity");
        let filter = storage_filter_at(host, level, pos);
        let config = storage_block_config_at(host, level, pos);
        // Upstream's node activeness (`calculateActive`): a storage block
        // whose redstone mode does not match its input is not part of the
        // network's storage, so a grid lists none of its items and refuses a
        // deposit into it.
        if !config.is_active(level.has_neighbor_signal(host, pos)) {
            continue;
        }
        let disk = with_core(|core| {
            core.blocks
                .get(&(dimension.to_owned(), pos))
                .cloned()
                .or_else(|| {
                    let entity = host.block_entity(level, pos)?;
                    let data = entity.data(host)?;
                    let mut disk = Disk::with_capacity(capacity);
                    if let Some(Tag::List(entries)) = field(&data, STORAGE_BLOCK_KEY) {
                        let times = saved_times(&data);
                        let (stored, stamped) =
                            stored_with_times(host, &compounds(entries), &times);
                        disk.set_entries(stored);
                        disk.set_times(stamped);
                    }
                    core.blocks
                        .insert((dimension.to_owned(), pos), disk.clone());
                    Some(disk)
                })
        })
        .unwrap_or_else(|| Disk::with_capacity(capacity))
        .with_filter(filter);
        let disk = config.apply(disk);
        out.push(LiveStorageBlock { pos, disk });
    }
    out
}

/// The saved payload of a storage block's disk: an empty list clears it. The
/// times travel in a second list, parallel to the stacks (a block saved before
/// times were tracked has none).
fn storage_block_data(host: &dyn Host, disk: &Disk<Net>) -> Compound {
    let mut stacks: Vec<Tag> = Vec::new();
    let mut times: Vec<Tag> = Vec::new();
    for entry in disk.entries() {
        if let Some(saved) = entry.stack().to_nbt(host) {
            stacks.push(Tag::Compound(saved));
            times.push(Tag::Long(disk.time(&entry.key()) as i64));
        }
    }
    Compound::from([
        (STORAGE_BLOCK_KEY.into(), Tag::List(stacks)),
        (STORAGE_BLOCK_TIMES_KEY.into(), Tag::List(times)),
    ])
}

/// A saved time list, parallel to a saved stack list.
fn saved_times(data: &Compound) -> Vec<u64> {
    match field(data, STORAGE_BLOCK_TIMES_KEY) {
        Some(Tag::List(entries)) => entries.iter().filter_map(saved_time).collect(),
        _ => Vec::new(),
    }
}

/// Write back every storage block whose contents changed, in the same
/// transaction the grid or machine used for the move. The order matches
/// [`live_blocks`], so each segment belongs to the block that produced it.
/// The cache is what the block's own tick flushes into its saved payload: the
/// engine rebuilds a mod block entity's payload from the tick's compound, so a
/// write made through `/data merge` or `merge_data` is lost on the next tick
/// (measured on 0.2.17's first in-game leg).
fn write_back_blocks(live: &[LiveStorageBlock], disks: &[Disk<Net>], dimension: &str) {
    for (block, entries) in live.iter().zip(disks.iter()) {
        if &block.disk == entries {
            continue;
        }
        with_core(|core| {
            core.blocks
                .insert((dimension.to_owned(), block.pos), entries.clone());
        });
    }
}

// --- the in-place disk upgrade (slice 12) ----------------------------------

/// The `refinedstorage:storage_disk_upgrade` crafting kind: upstream's
/// `StorageContainerUpgradeRecipe` — a smaller disk plus the bigger tier's
/// storage part becomes the bigger disk, the contents come across, and the
/// source disk's own storage part is returned.
const UPGRADE_KIND: &str = "storage_disk_upgrade";

/// The upgrade recipe as it crosses the API boundary: only the destination
/// variant, which is all upstream's serializer keeps (`{"type": …, "to": …}`).
#[derive(Clone, Debug, PartialEq, Eq, mod_api::Wire)]
struct UpgradeValue {
    /// The variant name the file's `to` field carries (`"4k"`, `"16k"`, `"64k"`).
    to: String,
}

/// The registered `storage_disk_upgrade` kind, with the item keys a matching
/// grid may name: a craft-time match takes no host, so the ids are resolved once
/// at registration and compared afterwards.
struct UpgradeKind {
    /// Every disk and storage part an upgrade may name, in variant order.
    keys: Vec<(&'static str, ItemKey)>,
}

impl UpgradeKind {
    /// The key of one of the ids an upgrade may name.
    fn key(&self, id: &str) -> Option<ItemKey> {
        self.keys
            .iter()
            .find(|(name, _)| *name == id)
            .map(|(_, key)| *key)
    }

    /// The id of the item a grid cell holds, `None` when it is not one of the
    /// kind's own items.
    fn id_of(&self, key: ItemKey) -> Option<&'static str> {
        self.keys
            .iter()
            .find(|(_, known)| *known == key)
            .map(|(name, _)| *name)
    }

    /// The grid's cells as ids. An empty cell stays `None`; a cell holding an
    /// item the kind does not name ends the whole answer, so a third item can
    /// never look like an empty cell to the rule.
    fn grid_ids(&self, grid: &CraftingGrid) -> Option<Vec<Option<&'static str>>> {
        let mut ids = Vec::with_capacity(grid.cells.len());
        for cell in &grid.cells {
            match cell {
                None => ids.push(None),
                Some(stack) => ids.push(Some(self.id_of(stack.item())?)),
            }
        }
        Some(ids)
    }
}

impl CraftingRecipeKind for UpgradeKind {
    type Value = UpgradeValue;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    /// The file is the serializer's own shape: a `to` variant and nothing else
    /// (the ingredients are derived from it, as upstream derives them).
    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        use mod_api::serde_json::Value;

        let value: Value =
            mod_api::serde_json::from_str(json).map_err(|error| error.to_string())?;
        if let Some(kind) = value.get("type").and_then(Value::as_str)
            && kind != format!("refinedstorage:{UPGRADE_KIND}")
        {
            return Err(format!("{kind} is not a storage disk upgrade"));
        }
        let to = value
            .get("to")
            .and_then(Value::as_str)
            .ok_or("a storage disk upgrade needs a \"to\" variant")?;
        if runtime::disk_of_variant(to).is_none() {
            return Err(format!("{to} is not a storage variant"));
        }
        Ok(UpgradeValue { to: to.to_owned() })
    }

    /// The client reads the same object back; the variant is one of five known
    /// bare names, so the literal needs no escaping.
    fn write(&self, value: &Self::Value) -> Result<String, String> {
        if runtime::disk_of_variant(&value.to).is_none() {
            return Err(format!("{} is not a storage variant", value.to));
        }
        Ok(format!("{{\"to\":\"{}\"}}", value.to))
    }

    fn matches(&self, value: &Self::Value, grid: CraftingGrid) -> bool {
        let Some(to_disk) = runtime::disk_of_variant(&value.to) else {
            return false;
        };
        let Some(ids) = self.grid_ids(&grid) else {
            return false;
        };
        runtime::upgrade_cells(&ids, to_disk).is_some()
    }

    fn assemble(&self, value: &Self::Value, grid: CraftingGrid) -> Option<ItemStack> {
        let to_disk = runtime::disk_of_variant(&value.to)?;
        let ids = self.grid_ids(&grid)?;
        let cells = runtime::upgrade_cells(&ids, to_disk)?;
        let source = grid.cells.get(cells.disk)?.as_ref()?;
        let mut out = ItemStack::new(self.key(to_disk)?, 1)?;
        carry_storage(source, &mut out, runtime::disk_capacity(to_disk)?);
        Some(out)
    }

    /// The source disk's own part goes back into the cell the disk left; every
    /// other cell is empty (the destination part is consumed by the craft).
    fn remaining_items(
        &self,
        value: &Self::Value,
        grid: CraftingGrid,
    ) -> Option<Vec<Option<ItemStack>>> {
        let to_disk = runtime::disk_of_variant(&value.to)?;
        let ids = self.grid_ids(&grid)?;
        let cells = runtime::upgrade_cells(&ids, to_disk)?;
        let source = ids.get(cells.disk).copied().flatten()?;
        let key = self.key(runtime::storage_part_of_disk(source)?)?;
        let mut remaining = vec![None; grid.cells.len()];
        remaining[cells.disk] = Some(ItemStack::new(key, 1)?);
        Some(remaining)
    }
}

/// Carry a source disk's saved contents onto the upgraded disk, recording the
/// destination's room: upstream's `transferTo` reuses the storage and the
/// destination item decides the capacity (its tooltip prints
/// `transferring ? capacity : …`). The saved stacks are compounds, so they move
/// verbatim instead of being decoded and re-created.
fn carry_storage(source: &ItemStack, to: &mut ItemStack, capacity: DiskCapacity) {
    let Some(saved) = source.get(&StorageComponent) else {
        return;
    };
    if saved.stacks.is_empty() {
        return;
    }
    let _ = to.set(
        &StorageComponent,
        SavedDisk {
            capacity: Some(capacity),
            stacks: saved.stacks,
            times: saved.times,
        },
    );
}

// --- a wireless grid's binding --------------------------------------------

/// The component that names the transmitter a wireless grid is bound to:
/// upstream's `GlobalPos` — a dimension id and a block position — in the
/// `refinedstorage:network_location` component.
struct NetworkLocation;

impl Component for NetworkLocation {
    type Value = Binding;

    fn id(&self) -> &str {
        NETWORK_LOCATION
    }

    fn decode(&self, value: &Tag) -> Option<Binding> {
        let Tag::Compound(compound) = value else {
            return None;
        };
        let Some(Tag::String(dimension)) = field(compound, "dimension") else {
            return None;
        };
        let Some(Tag::IntArray(pos)) = field(compound, "pos") else {
            return None;
        };
        let [x, y, z] = pos.as_slice() else {
            return None;
        };
        Some(Binding::new(dimension.to_string_lossy(), [*x, *y, *z]))
    }

    fn encode(&self, value: Binding) -> Tag {
        Tag::Compound(Compound::from([
            ("dimension".into(), Tag::String(value.dimension().into())),
            ("pos".into(), Tag::IntArray(value.pos().to_vec())),
        ]))
    }
}

/// The transmitter a wireless grid item is bound to, from its component.
fn binding_of(stack: &ItemStack) -> Option<Binding> {
    stack.get(&NetworkLocation)
}

/// `stack` with its binding component set to `binding`.
fn with_binding(mut stack: ItemStack, binding: &Binding) -> ItemStack {
    let _ = stack.set(&NetworkLocation, binding.clone());
    stack
}

/// Bind the held wireless grid to the transmitter at `pos`: its dimension and
/// position in the item's own component (`NetworkItemHelperImpl.bind`), in one
/// transaction, and tell the player. False when the hand or the player is gone.
fn bind_grid(
    host: &mut dyn ServerHost,
    uuid: u128,
    hand: Hand,
    pos: [i32; 3],
    stack: &ItemStack,
) -> bool {
    let Some(player) = host.player(uuid) else {
        return false;
    };
    let Some(slot) = held_slot(host, &player, hand) else {
        return false;
    };
    let binding = Binding::new(host.dimension().to_owned(), pos);
    let bound = with_binding(stack.clone(), &binding);
    let wrote = host
        .transaction(|host, _tx| player.set_inventory_slot(host, slot, Some(bound)))
        .is_ok();
    if wrote {
        tell(
            host,
            uuid,
            &format!("Wireless grid bound to {}.", binding_name(&binding)),
        );
    }
    wrote
}

// --- the wireless grid's own buffer ---------------------------------------

/// The wireless grid's charge, in its own `refinedstorage:energy` component
/// (upstream's `ItemEnergyStorage`): a grid carrying none reads empty.
struct Battery;

impl Component for Battery {
    type Value = u32;

    fn id(&self) -> &str {
        ENERGY_COMPONENT
    }

    fn decode(&self, value: &Tag) -> Option<u32> {
        match value {
            Tag::Int(held) => u32::try_from(*held).ok(),
            _ => None,
        }
    }

    fn encode(&self, value: u32) -> Tag {
        Tag::Int(i32::try_from(value).unwrap_or(i32::MAX))
    }
}

/// What the stack holds: its charge, or nothing when it carries none.
fn battery_of(stack: &ItemStack) -> u32 {
    stack.get(&Battery).unwrap_or(0)
}

/// `stack` with its charge set to `energy`.
fn with_battery(mut stack: ItemStack, energy: u32) -> ItemStack {
    let _ = stack.set(&Battery, energy);
    stack
}

/// The grid's own buffer as the item energy capability answers it (NeoForge's
/// `Capabilities.Energy.ITEM`, the port's fifth capability), so an FE charger
/// fills the same component the port's own charges drain.
struct GridBattery(ItemPlace, u32);

impl mod_api::EnergyHandler for GridBattery {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        self.0.stack(host).map_or(0, |stack| battery_of(&stack))
    }

    fn capacity(&self, _: &mut dyn ServerHost) -> u32 {
        self.1
    }

    fn insert(&self, host: &mut dyn ServerHost, tx: &mod_api::Transaction, amount: u32) -> u32 {
        let held = self.amount(host);
        let went = amount.min(self.1.saturating_sub(held));
        match went {
            0 => 0,
            went if store_battery(host, tx, &self.0, held + went) => went,
            _ => 0,
        }
    }

    fn extract(&self, host: &mut dyn ServerHost, tx: &mod_api::Transaction, amount: u32) -> u32 {
        let held = self.amount(host);
        let came = amount.min(held);
        match came {
            0 => 0,
            came if store_battery(host, tx, &self.0, held - came) => came,
            _ => 0,
        }
    }
}

/// Put `energy` into the stack at `place`, in `tx`: whether it went.
///
/// A **held** grid is rewritten through the player's own slot, as a binding is
/// (`bind_grid`). An exchange of the hand is not interchangeable with it: in
/// creative a hand's extract gives without losing the stack, so `exchange`
/// leaves the old, uncharged grid in the hand and puts the charged one in the
/// inventory — measured in this slice's first leg, and the reason the SDK's
/// stock `ItemComponentEnergy` cannot charge a held grid. Every other place is
/// a container slot, whose exchange is the right write.
fn store_battery(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    place: &ItemPlace,
    energy: u32,
) -> bool {
    let Some(stack) = place.stack(host) else {
        return false;
    };
    let changed = with_battery(stack, energy);
    match place {
        ItemPlace::PlayerHand { player, hand } => {
            let (uuid, hand) = (*player, *hand);
            let Some(player) = host.player(uuid) else {
                return false;
            };
            let Some(slot) = held_slot(host, &player, hand) else {
                return false;
            };
            host.transaction(|host, _tx| {
                player.set_inventory_slot(host, slot, Some(changed.clone()))
            })
            .is_ok()
        }
        _ => place.exchange(host, tx, &ItemResource::of(&changed), 1) == 1,
    }
}

/// The grid's own buffer, read through the item energy capability the same way
/// a write goes: `(stored, capacity)`, or none where the held item is not a
/// wireless grid (the port answers `ITEM_ENERGY` for that item only).
fn grid_energy(host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<(u32, u32)> {
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    let handler = place.capability(host, &ITEM_ENERGY)?;
    Some((handler.amount(host), handler.capacity(host)))
}

/// Pay `used` from the held wireless grid's own buffer, inside a transaction
/// through the item's capability: how much is left, or the refusal that names
/// the item's energy. A grid whose buffer cannot pay does the use not at all,
/// which is upstream's gate on an item's storage (`stored >= getEnergyUsage()`).
fn pay_grid(
    host: &mut dyn ServerHost,
    uuid: u128,
    hand: Hand,
    used: WirelessUse,
) -> Result<u32, Refusal> {
    let cost = used.cost();
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    let Some(handler) = place.capability(host, &ITEM_ENERGY) else {
        // Not a wireless grid (or no buffer): nothing to pay from.
        return Err(Refusal::NoItemEnergy { stored: 0, cost });
    };
    let stored = handler.amount(host);
    let left = runtime::charge_item(stored, used)?;
    let took = host
        .transaction(|host, tx| {
            Ok::<u32, mod_api::PlayerDataRefusal>(handler.extract(host, tx, cost))
        })
        .unwrap_or(0);
    if took == cost {
        Ok(left)
    } else {
        // The item could not be rewritten (a stack of one in a read-only place):
        // the use does not happen either, so the gate and the charge agree.
        Err(Refusal::NoItemEnergy { stored, cost })
    }
}

// --- the wireless grid item ------------------------------------------------

/// The wireless grid: bind it on a transmitter, use it to open that network's
/// grid view from anywhere inside the transmitter's range.
struct WirelessGrid;

#[mod_api::horizon_part]
impl ItemPart for WirelessGrid {
    /// Using the grid on a wireless transmitter stores the transmitter's
    /// dimension and position in the item (`NetworkItemHelperImpl.bind`); on
    /// any other block the click is left alone.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if event.stack.item() != keys().wireless_grid {
            return None;
        }
        let HostSide::Server(host) = host else {
            // The client predicts the swing; only the server writes the item.
            return Some(InteractionResult::Success);
        };
        if kind_at(host, event.pos) != Some(Kind::WirelessTransmitter) {
            return None;
        }
        if bind_grid(host, event.player, event.hand, event.pos, event.stack) {
            return Some(InteractionResult::Success);
        }
        Some(InteractionResult::Fail)
    }

    /// Using the grid opens the network its transmitter exposes, or names the
    /// reason it cannot (`NetworkItemContextImpl.resolveNetwork` +
    /// `NetworkItemPlayerValidator.isValid`).
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.stack.item() != keys().wireless_grid {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        open_wireless_grid(host, event.player, event.stack, event.hand);
        Some(InteractionResult::Success)
    }
}

/// The player's inventory slot the item of `hand` lives in: the hotbar slot
/// they hold for the main hand, the off-hand slot (40) for the other.
fn held_slot(host: &dyn Host, player: &mod_api::PlayerRef, hand: Hand) -> Option<u32> {
    match hand {
        Hand::Main => Some(player.selected_slot(host)? as u32),
        Hand::Off => Some(40),
    }
}

/// The resolve a wireless grid's use makes, and what it does with it: the
/// bound transmitter's network, or the reason the use is refused. A successful
/// resolve then pays the item's own 5 FE for the open (slice 9): the grid is an
/// item with a buffer of its own, and an empty one opens nothing.
fn open_wireless_grid(host: &mut dyn ServerHost, uuid: u128, stack: &ItemStack, hand: Hand) {
    let Some(binding) = binding_of(stack) else {
        tell(
            host,
            uuid,
            "The wireless grid is not bound: use it on a wireless transmitter first.",
        );
        return;
    };
    let Some(player) = host.player(uuid) else {
        return;
    };
    let Some(from) = player.entity().position(host) else {
        return;
    };
    let here = host.dimension().to_owned();
    // Upstream's `resolveNetwork`: the bound dimension's server level, the
    // chunk loaded, and the block entity there a network target.
    let Some(level) = host.level(binding.dimension()) else {
        tell(
            host,
            uuid,
            &format!(
                "Wireless grid {}: no level {} is open.",
                binding_name(&binding),
                binding.dimension()
            ),
        );
        return;
    };
    if node_at(host, level, binding.pos())
        .first()
        .map(|node| node.kind)
        != Some(Kind::WirelessTransmitter)
    {
        tell(
            host,
            uuid,
            &format!(
                "Wireless grid {}: no wireless transmitter there any more.",
                binding_name(&binding)
            ),
        );
        return;
    }
    let net = network_in(host, level, binding.pos());
    let online = net.online();
    let distance = runtime::distance(from, binding.pos());
    let range = range_at(host, level, binding.pos());
    let fit = fit_at(host, level, binding.pos(), TRANSMITTER_SLOTS);
    let charge = runtime::usage(Kind::WirelessTransmitter, fit, 0);
    let energy = runtime::Energy::new(stored_in(host, level, &net), charge);
    match runtime::admit(online, here == binding.dimension(), energy, distance, range) {
        Ok(()) => match pay_grid(host, uuid, hand, WirelessUse::Open) {
            Ok(_) => show_wireless_grid(host, uuid, &binding, level, distance, range, hand),
            Err(refusal) => tell(
                host,
                uuid,
                &format!(
                    "Wireless grid {}: refused ({refusal}).",
                    binding_name(&binding)
                ),
            ),
        },
        Err(refusal) => tell(
            host,
            uuid,
            &format!(
                "Wireless grid {}: refused ({refusal}).",
                binding_name(&binding)
            ),
        ),
    }
}

/// `x,y,z in dimension`, as the wireless grid's lines spell a binding.
fn binding_name(binding: &Binding) -> String {
    format!(
        "{},{},{} in {}",
        binding.pos()[0],
        binding.pos()[1],
        binding.pos()[2],
        binding.dimension()
    )
}

/// Open the 9×6 grid view of `net` as a chest menu in place of whatever the
/// player had open, and remember it so its clicks can move items.
fn show_wireless_grid(
    host: &mut dyn ServerHost,
    uuid: u128,
    binding: &Binding,
    level: LevelRef,
    distance: f64,
    range: u32,
    hand: Hand,
) {
    // Open empty and let the refresh fill it: one place computes the view.
    let items: Vec<Option<ItemStack>> = vec![None; GRID_SLOTS];
    let opened = host.open_menu(
        uuid,
        WIRELESS_GRID_ROWS,
        Text::literal(WIRELESS_GRID_TITLE),
        items.clone(),
        MenuReplace::InPlace,
    );
    let Ok(Some(window)) = opened else {
        tell(host, uuid, "The wireless grid could not open a menu.");
        return;
    };
    with_core(|core| {
        core.menus.insert(
            (uuid, window),
            OpenGrid::Wireless {
                binding: binding.clone(),
                view: items,
                hand,
            },
        );
    });
    refresh_menu(host, uuid, window, binding, level);
    tell(
        host,
        uuid,
        &format!(
            "Wireless grid {}: opened ({distance:.1} of {}).",
            binding_name(binding),
            runtime::range_label(range)
        ),
    );
}

/// The stacks a menu shows, from a view: one menu slot per entry, in order.
fn view_items(entries: &[Net]) -> Vec<Option<ItemStack>> {
    let mut items: Vec<Option<ItemStack>> = vec![None; GRID_SLOTS];
    for (slot, entry) in items.iter_mut().zip(entries.iter()) {
        *slot = Some(entry.stack().clone());
    }
    items
}

/// What a view promises the network's other views, by resource key and count.
fn promises_of(host: &dyn Host, items: &[Option<ItemStack>]) -> Vec<(String, u32)> {
    items
        .iter()
        .flatten()
        .map(|stack| (resource_key(host, stack), stack.count()))
        .collect()
}

// --- a wireless grid's live view ------------------------------------------

/// One disk of a network read where it lies: its drive and slot, the disk item
/// and the contents read from that item's component.
///
/// A wireless grid reads its network's disks **live** rather than through the
/// tick-maintained cache: its transmitter can be in a level that is not in
/// place, whose drives do not tick, and the item's own view must never be a
/// tick behind the disk it withdraws from.
struct LiveDisk {
    drive: [i32; 3],
    slot: usize,
    item: ItemStack,
    disk: Disk<Net>,
    /// The drive's saved configuration: every disk it holds is read under it
    /// (upstream's `StorageConfigurationContainer` applies to the drive's one
    /// storage node). Kept beside the raw disk so the write-back compares the
    /// contents, not the settings.
    config: runtime::DriveConfig,
}

/// Every storage disk of `net`, read from the drives' own slots in `level`.
fn live_disks(host: &dyn Host, level: LevelRef, net: &runtime::Network) -> Vec<LiveDisk> {
    let mut out = Vec::new();
    for drive in net.of_kind(Kind::DiskDrive) {
        let Some(entity) = host.block_entity(level, drive) else {
            continue;
        };
        let config = drive_config_of(host, entity);
        for slot in 0..DRIVE_SLOTS {
            let Ok(Some(item)) = entity.item_slot(host, slot as u32) else {
                continue;
            };
            if !is_disk(&item) {
                continue;
            }
            let disk = read_disk(host, &item);
            out.push(LiveDisk {
                drive,
                slot,
                item,
                disk,
                config: config.clone(),
            });
        }
    }
    out
}

/// What a set of live disks holds, as the runtime's network functions take it:
/// each disk under its drive's saved configuration and filter.
fn disks_of(live: &[LiveDisk]) -> Vec<Disk<Net>> {
    live.iter()
        .map(|disk| disk.config.apply(disk.disk.clone()))
        .collect()
}

/// Write every disk whose contents changed back into its item, and that item
/// into the drive's slot, inside a transaction the caller already opened: a
/// machine's
/// work pass moves items out of a neighbour and puts the disks back in one go,
/// so a failure between the two cannot lose them. Only the contents are
/// compared: the drive's configuration rides on the disk the network used, not
/// on what the item saves.
fn write_back_in(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    level: LevelRef,
    live: &[LiveDisk],
    disks: &[Disk<Net>],
) {
    for (disk, entries) in live.iter().zip(disks.iter()) {
        if disk.disk.entries() == entries.entries() && disk.disk.times() == entries.times() {
            continue;
        }
        let mut item = disk.item.clone();
        write_disk(host, &mut item, entries);
        let Some(entity) = host.block_entity(level, disk.drive) else {
            continue;
        };
        let _ = entity.set_item_slot(host, tx, disk.slot as u32, Some(item));
    }
}

// --- the external storage (slice 14) ---------------------------------------

/// A network's external storage, read where it lies: the block, the container
/// it faces, and that container's contents as one unlimited network storage.
/// The inventory is read live on every use (upstream's external-storage node
/// watches its source for changes), so a `/data merge` or a player's hand edit
/// shows up on the next tick without a cache to invalidate.
struct LiveExternal {
    target: [i32; 3],
    side: Face,
    disk: Disk<Net>,
}

/// The `facing` state of a block in `level` (the level-aware form of
/// [`facing_at`]: a wireless grid may read a network in another dimension).
fn facing_in(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Face> {
    level
        .block_property(host, pos, "facing")
        .as_deref()
        .and_then(Face::from_property)
}

/// The `direction` state of a detector in `level`: the face it points at
/// (upstream's own property name on `AbstractDirectionalBlock`; `facing` is the
/// transmitter's and the machines').
fn direction_in(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Face> {
    level
        .block_property(host, pos, "direction")
        .as_deref()
        .and_then(Face::from_property)
}

/// The network kind of a block state handle: a Part's redstone events carry a
/// state, not a position, and `state_block` is a registry read (no world
/// access), so this works from `is_signal_source`'s bare `LevelHost`.
fn kind_of_state(level: &dyn LevelHost, state: BlockState) -> Option<Kind> {
    level.state_block(state).and_then(Kind::from_block)
}

/// A boolean state property of a block state handle; false when the property
/// is absent, which is never a reason to emit a signal.
fn state_flag(level: &dyn LevelHost, state: BlockState, key: &str) -> bool {
    state_property_of(level, state, key).as_deref() == Some("true")
}

/// One property of a block state, read from the state's own string
/// (`minecraft:detector[direction=north,powered=false,...]`). The host a
/// `block_signal` runs on does not implement `LevelHost::state_property` at
/// this pin (measured: the server thread panicked with `not implemented:
/// LevelHost::state_property` when a drive's redstone read queried a detector),
/// while `state_string` is implemented on every host.
fn state_property_of(level: &dyn LevelHost, state: BlockState, key: &str) -> Option<String> {
    let text = level.state_string(state)?;
    let properties = text.split_once('[')?.1.strip_suffix(']')?;
    properties.split(',').find_map(|pair| {
        let (name, value) = pair.split_once('=')?;
        (name == key).then(|| value.to_owned())
    })
}

/// Every external storage of `net`, read from the container each one faces.
fn live_external(
    host: &mut dyn ServerHost,
    level: LevelRef,
    net: &runtime::Network,
) -> Vec<LiveExternal> {
    let mut out = Vec::new();
    for pos in net.of_kind(Kind::ExternalStorage) {
        let Some(face) = facing_in(host, level, pos) else {
            continue;
        };
        let target = neighbour(pos, face);
        let side = face.opposite();
        let Some(handler) = level.capability(host, &ITEMS, target, Some(direction(side))) else {
            continue;
        };
        let mut entries = Vec::new();
        for slot in 0..handler.size(host) {
            let Some(resource) = handler.resource(host, slot) else {
                continue;
            };
            let amount = handler.amount(host, slot);
            if amount > 0
                && let Some(stack) = resource.to_stack(amount)
            {
                entries.push(Net::of(host, &stack));
            }
        }
        let external = runtime::External::of(entries);
        out.push(LiveExternal {
            target,
            side,
            disk: external.disk().clone(),
        });
    }
    out
}

/// The storages the network functions take. External storages come **first**:
/// the port has no insertion-priority surface, so an empty disk in a drive
/// would otherwise shadow the chest forever and the block would be inert.
fn external_disks(live: &[LiveExternal]) -> Vec<Disk<Net>> {
    live.iter().map(|storage| storage.disk.clone()).collect()
}

/// The storages the network functions take, external first (see above).
fn network_disks(live: &[LiveDisk], external: &[LiveExternal]) -> Vec<Disk<Net>> {
    external_disks(external)
        .into_iter()
        .chain(disks_of(live))
        .collect()
}

// --- the relay's storage pass-through (slice 16) ----------------------------

/// A relay whose output node is in the network being used, passing the input
/// network's storage through. Upstream's `RelayComponentType.STORAGE` applies
/// network A's `StorageNetworkComponent` to network B's `RelayOutputStorage`;
/// the port materialises it as A's live disks and external storages.
struct LiveRelay {
    live: Vec<LiveDisk>,
    external: Vec<LiveExternal>,
    blocks: Vec<LiveStorageBlock>,
}

/// Everything a network can store: relay pass-throughs first, then its own
/// external storages, then its drives' disks. One `disks()` view and one
/// `write_back()` keep every consumer (grid, machine, interface, wireless view
/// and `/refinedstorage info`) agreeing about what a relay exposes.
struct Storages {
    relay: Vec<LiveRelay>,
    live: Vec<LiveDisk>,
    external: Vec<LiveExternal>,
    blocks: Vec<LiveStorageBlock>,
}

const FACES: [Face; 6] = [
    Face::North,
    Face::East,
    Face::South,
    Face::West,
    Face::Up,
    Face::Down,
];

/// Whether a relay passes storage. Default on (upstream ships in pass-through
/// mode); only an explicit `false` state turns it off.
fn relay_storage_on(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block_property(host, pos, RELAY_STORAGE_PROPERTY)
        .as_deref()
        != Some("false")
}

/// The input network a relay at `pos` passes, read from a network block on any
/// face but its output `facing` (upstream's input-node connection rule).
fn relay_input_network(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
    output: Face,
) -> Option<runtime::Network> {
    FACES
        .into_iter()
        .filter(|face| *face != output)
        .map(|face| neighbour(pos, face))
        .find(|at| !node_at(host, level, *at).is_empty())
        .map(|at| network_in(host, level, at))
        .filter(|net| net.online())
}

/// Read every active relay pass-through of `net`, including the input networks'
/// live disks and faced inventories.
///
/// A relay block contributes one node to each of its two networks: the input node
/// to the network on its other faces, the output node to the network through its
/// `facing` side. Only the **output** network passes storage through. The census
/// stores `(Kind, pos)` and loses that role, so the role is recovered by asking
/// whether the block on the output face belongs to `net` — exactly the rule the
/// output node's connection strategy uses. Without this check a network would
/// pass its own storage to itself and double every total. Both nodes can appear
/// in one flood fill (a `/refinedstorage info` at the relay block visits both),
/// so positions are deduplicated too.
fn live_relay(
    host: &mut dyn ServerHost,
    level: LevelRef,
    net: &runtime::Network,
) -> Vec<LiveRelay> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for pos in net.of_kind(Kind::Relay) {
        if !seen.insert(pos) {
            continue;
        }
        if !relay_storage_on(host, level, pos) {
            continue;
        }
        let Some(face) = facing_in(host, level, pos) else {
            continue;
        };
        let output_side = neighbour(pos, face);
        if !net.contains(output_side) {
            continue;
        }
        let Some(input) = relay_input_network(host, level, pos, face) else {
            continue;
        };
        out.push(LiveRelay {
            live: live_disks(host, level, &input),
            external: live_external(host, level, &input),
            blocks: live_blocks(host, level, &input, host.dimension()),
        });
    }
    out
}

/// The full storage view of `net`: relay pass-throughs, own external storages,
/// own drives.
fn storages(host: &mut dyn ServerHost, level: LevelRef, net: &runtime::Network) -> Storages {
    Storages {
        relay: live_relay(host, level, net),
        live: live_disks(host, level, net),
        external: live_external(host, level, net),
        blocks: live_blocks(host, level, net, host.dimension()),
    }
}

impl Storages {
    fn disks(&self) -> Vec<Disk<Net>> {
        self.relay
            .iter()
            .flat_map(|r| {
                network_disks(&r.live, &r.external)
                    .into_iter()
                    .chain(r.blocks.iter().map(|block| block.disk.clone()))
            })
            .chain(network_disks(&self.live, &self.external))
            .chain(self.blocks.iter().map(|block| block.disk.clone()))
            .collect()
    }

    /// Write every changed storage back to the container (or disk cache) it
    /// came from, inside the caller's transaction. The disk order is the same
    /// as `disks()`, so each segment belongs to the storage that produced it.
    fn write_back(
        &self,
        host: &mut dyn ServerHost,
        tx: &mod_api::Transaction,
        level: LevelRef,
        dimension: &str,
        disks: &[Disk<Net>],
    ) {
        let mut at = 0;
        for relay in &self.relay {
            let len = relay.external.len() + relay.live.len() + relay.blocks.len();
            let segment = &disks[at..at + len];
            write_back_external_in(
                host,
                tx,
                level,
                &relay.external,
                &segment[..relay.external.len()],
            );
            write_back_in(
                host,
                tx,
                level,
                &relay.live,
                &segment[relay.external.len()..relay.external.len() + relay.live.len()],
            );
            write_back_blocks(
                &relay.blocks,
                &segment[relay.external.len() + relay.live.len()..],
                dimension,
            );
            at += len;
        }
        let own = &disks[at..];
        write_back_external_in(host, tx, level, &self.external, &own[..self.external.len()]);
        let local = &own[self.external.len()..];
        write_back_in(host, tx, level, &self.live, &local[..self.live.len()]);
        write_back_blocks(&self.blocks, &local[self.live.len()..], dimension);
    }
}

/// Write every external storage whose contents changed back into the container
/// it faces, inside the caller's transaction. The whole container *is* the
/// exposed storage, so the write replaces its contents with the resulting
/// disk's entries — never the pre-change snapshot (that would undo the move)
/// and never a raw `Items` list on top of the engine's own spill.
fn write_back_external_in(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    level: LevelRef,
    live: &[LiveExternal],
    disks: &[Disk<Net>],
) {
    for (storage, disk) in live.iter().zip(disks.iter()) {
        if &storage.disk == disk {
            continue;
        }
        let Some(handler) =
            level.capability(host, &ITEMS, storage.target, Some(direction(storage.side)))
        else {
            continue;
        };
        for slot in 0..handler.size(host) {
            let Some(resource) = handler.resource(host, slot) else {
                continue;
            };
            let amount = handler.amount(host, slot);
            if amount > 0 {
                let _ = handler.extract(host, tx, slot, &resource, amount);
            }
        }
        for entry in disk.entries() {
            let resource = ItemResource::of(entry.stack());
            let _ = handler.insert_any(host, tx, &resource, entry.count());
        }
    }
}

/// The promises every other view of `net` makes, so this view never shows what
/// one of them already shows. A view of another network in the same dimension
/// is not one of them: it holds its own stock.
fn promises_elsewhere(net: &runtime::Network, dimension: &str, place: Place) -> Vec<(String, u32)> {
    let key = ViewKey::new(dimension, net.anchor(), place);
    with_core(|core| core.promises.promised_elsewhere(&key))
}

/// A grid's open menu: what it shows and what it moves items through.
#[derive(Clone, Debug)]
enum OpenGrid {
    /// A wireless grid bound to a transmitter: its network is read at the binding.
    Wireless {
        binding: Binding,
        view: Vec<Option<ItemStack>>,
        hand: Hand,
    },
    /// A portable grid: the disk in the holder is its whole storage, and the
    /// buffer is the last known charge (the capability cannot answer at
    /// `ServerTickStart`, so the block's own tick keeps it exact).
    Portable {
        holder: Holder,
        view: Vec<Option<ItemStack>>,
        stored: u32,
    },
    /// A crafting grid: the block it belongs to, and the last contents the
    /// menu was written with (the matrix is the block entity's own slots).
    Crafting {
        dimension: String,
        pos: [i32; 3],
        shown: Vec<Option<ItemStack>>,
    },
    /// A pattern grid: the block it belongs to, and the last contents the
    /// menu was written with (the matrix and the pattern slots are the block
    /// entity's own).
    Pattern {
        dimension: String,
        pos: [i32; 3],
        shown: Vec<Option<ItemStack>>,
    },
}

/// Where a portable grid's disk lives: the hand holding the item form, or the
/// in-world block's saved data. The block's dimension is fixed at the open:
/// a later tick or click is not guaranteed to act in the block's dimension.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Holder {
    Hand(Hand),
    Block { dimension: String, pos: [i32; 3] },
}

/// A click in a grid's menu: what the click asks for, applied to the live disks
/// and the player's own slots.
pub(crate) fn on_menu_clicked(host: &mut dyn ServerHost, event: &MenuClickedEvent) {
    let uuid = event.uuid;
    let window = event.window;
    let Some(open) = with_core(|core| core.menus.get(&(uuid, window)).cloned()) else {
        return;
    };
    let Some(menu) = host.menu(uuid, window) else {
        return;
    };
    let Ok(slot) = usize::try_from(event.slot) else {
        return;
    };
    let (region, view_slot) = match menu.slot_backing(host, slot) {
        Some(MenuSlotBacking::Native(index)) => (Region::View, Some(index)),
        Some(MenuSlotBacking::Player(_)) => (Region::Inventory, None),
        _ => return,
    };
    match open {
        OpenGrid::Wireless {
            binding,
            view,
            hand,
        } => click_wireless(
            host, event, uuid, window, menu, slot, region, view_slot, &binding, &view, hand,
        ),
        OpenGrid::Portable { holder, view, .. } => click_portable(
            host, event, uuid, window, menu, slot, region, view_slot, holder, &view,
        ),
        OpenGrid::Crafting { .. } => click_crafting(host, event, uuid, window, menu, slot),
        OpenGrid::Pattern { .. } => click_pattern(host, event, uuid, window, menu, slot),
    }
}

/// A click in a wireless grid's menu.
#[expect(
    clippy::too_many_arguments,
    reason = "the click's fields are read once, and grouping them would invent a type for one call"
)]
fn click_wireless(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    uuid: u128,
    window: i32,
    menu: MenuRef,
    slot: usize,
    region: Region,
    view_slot: Option<usize>,
    binding: &Binding,
    view: &[Option<ItemStack>],
    hand: Hand,
) {
    let Some(level) = host.level(binding.dimension()) else {
        return;
    };
    let net = network_in(host, level, binding.pos());
    let storages = storages(host, level, &net);
    let mut disks = storages.disks();
    stamp(host, &mut disks);
    let carried = menu.carried(host).flatten();
    let slot_has = match view_slot {
        Some(index) => view.get(index).is_some_and(Option::is_some),
        None => menu.slot(host, slot).flatten().is_some(),
    };
    let cursor = cursor_shape(host, &carried, view_slot, view);
    let plan = plan_click(
        region,
        slot_has,
        cursor,
        u8::from(event.button == 1),
        event.mode == 1,
    );
    // A click that moves items into or out of the network pays the grid's own
    // 5 FE first (upstream's `WIRELESS_GRID_INSERT`/`_EXTRACT`): an empty grid
    // moves nothing, and says why, while the network keeps its own buffer.
    let used = match plan {
        Plan::Withdraw { .. } => Some(WirelessUse::Extract),
        Plan::Deposit { .. } => Some(WirelessUse::Insert),
        _ => None,
    };
    if let Some(used) = used
        && let Err(refusal) = pay_grid(host, uuid, hand, used)
    {
        tell(
            host,
            uuid,
            &format!(
                "Wireless grid {}: refused ({refusal}).",
                binding_name(binding)
            ),
        );
        return;
    }
    let click = Click {
        player: uuid,
        menu,
        region,
        slot,
        view_slot,
        carried: carried.as_ref(),
    };
    let moved = apply_plan(host, &click, &plan, &mut disks);
    if moved {
        let _ = host.transaction(|host, tx| {
            let dimension = host.dimension().to_owned();
            storages.write_back(host, tx, level, &dimension, &disks);
            Ok::<(), mod_api::PlayerDataRefusal>(())
        });
    }
    refresh_menu(host, uuid, window, binding, level);
}

/// A click in a portable grid's menu: its first slot moves the one disk, the
/// other 53 move the disk's own contents, and each moving click pays 5 FE.
#[expect(
    clippy::too_many_arguments,
    reason = "the click's fields are read once, and grouping them would invent a type for one call"
)]
fn click_portable(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    uuid: u128,
    window: i32,
    menu: MenuRef,
    slot: usize,
    region: Region,
    view_slot: Option<usize>,
    holder: Holder,
    view: &[Option<ItemStack>],
) {
    let carried = menu.carried(host).flatten();
    // Slot 0 is the disk's own, not part of the view.
    if region == Region::View && view_slot == Some(0) {
        click_disk_slot(
            host,
            uuid,
            menu,
            holder.clone(),
            &menu.cursor(),
            event.mode == 1,
        );
        refresh_portable(host, uuid, window);
        return;
    }
    // A quick-moved storage disk belongs in the disk slot, never inside the disk.
    if region == Region::Inventory
        && event.mode == 1
        && let Some(stack) = menu.slot(host, slot).flatten()
        && runtime::is_storage_disk(&stack.item().id(&*host))
    {
        click_disk_slot(
            host,
            uuid,
            menu,
            holder.clone(),
            &ItemPlace::MenuSlot { menu, slot },
            true,
        );
        refresh_portable(host, uuid, window);
        return;
    }
    let slot_has = match view_slot {
        Some(index) => view.get(index).is_some_and(Option::is_some),
        None => menu.slot(host, slot).flatten().is_some(),
    };
    let cursor = cursor_shape(host, &carried, view_slot, view);
    let plan = plan_click(
        region,
        slot_has,
        cursor,
        u8::from(event.button == 1),
        event.mode == 1,
    );
    // A plain cursor move in the player's own slots needs no disk: it is how
    // the disk itself is picked up before it goes into the disk slot.
    if matches!(plan, Plan::Inventory(_)) {
        let click = Click {
            player: uuid,
            menu,
            region,
            slot,
            view_slot,
            carried: carried.as_ref(),
        };
        let mut none: [Disk<Net>; 0] = [];
        apply_plan(host, &click, &plan, &mut none);
        return;
    }
    let Some(disk_stack) = portable_disk(host, uuid, holder.clone()) else {
        return;
    };
    let mut disks = [read_disk(&*host, &disk_stack)];
    stamp(host, &mut disks);
    let used = match plan {
        Plan::Withdraw { .. } => Some(PortableUse::Extract),
        Plan::Deposit { .. } => Some(PortableUse::Insert),
        _ => None,
    };
    if let Some(used) = used
        && let Err(refusal) = pay_portable(host, uuid, holder.clone(), used)
    {
        tell(host, uuid, &format!("Portable grid: refused ({refusal})."));
        return;
    }
    let click = Click {
        player: uuid,
        menu,
        region,
        slot,
        view_slot,
        carried: carried.as_ref(),
    };
    apply_plan_committing(host, &click, &plan, &mut disks, |host, _tx, disks| {
        let mut changed = disk_stack;
        write_disk(&*host, &mut changed, &disks[0]);
        write_holder(host, uuid, holder, Some(&changed)).is_ok()
    });
    refresh_portable(host, uuid, window);
}

/// A click on a portable grid's one disk slot, or a quick-move of a disk onto
/// it: move the disk between the slot and the player (or the inventory, on a
/// quick-move), and keep the holder and the menu in step in one transaction.
fn click_disk_slot(
    host: &mut dyn ServerHost,
    uuid: u128,
    menu: MenuRef,
    holder: Holder,
    source: &ItemPlace,
    quick_move: bool,
) {
    let disk = portable_disk(host, uuid, holder.clone());
    let held = match source.stack(host) {
        None => Held::Empty,
        Some(stack) if runtime::is_storage_disk(&stack.item().id(&*host)) => Held::Disk,
        Some(_) => Held::Other,
    };
    let slot = ItemPlace::MenuSlot { menu, slot: 0 };
    match runtime::disk_slot_plan(disk.is_some(), held, quick_move) {
        DiskSlotPlan::Nothing => {}
        DiskSlotPlan::Refuse => tell(host, uuid, "The disk slot takes one storage disk."),
        DiskSlotPlan::Put => {
            let _ = host.transaction(|host, tx| {
                if move_between(host, tx, source, &slot, 1) == 0 {
                    return Err(DiskRefusal::WriteRefused);
                }
                let one = slot.stack(host).ok_or(DiskRefusal::WriteRefused)?;
                write_holder(host, uuid, holder, Some(&one))
            });
        }
        DiskSlotPlan::Take => {
            let _ = host.transaction(|host, tx| {
                let Some(disk) = portable_disk(host, uuid, holder.clone()) else {
                    return Err(DiskRefusal::WriteRefused);
                };
                let moved = if quick_move {
                    let Some(player) = host.player(uuid) else {
                        return Err(DiskRefusal::WriteRefused);
                    };
                    let resource = ItemResource::of(&disk);
                    player
                        .entity()
                        .capability(host, &mod_api::ENTITY_ITEMS, ())
                        .map_or(0, |handler| {
                            handler.insert_any(host, tx, &resource, disk.count())
                        })
                } else {
                    move_between(host, tx, &slot, &menu.cursor(), disk.count())
                };
                if moved == 0 {
                    return Err(DiskRefusal::WriteRefused);
                }
                write_holder(host, uuid, holder, None)
            });
        }
    }
}

/// The disk in a portable grid's slot, from wherever the holder keeps it.
fn portable_disk(host: &mut dyn ServerHost, uuid: u128, holder: Holder) -> Option<ItemStack> {
    let saved = match holder {
        Holder::Hand(hand) => {
            let stack = ItemPlace::PlayerHand { player: uuid, hand }.stack(host)?;
            stack.get(&PortableDiskComponent)?
        }
        Holder::Block { dimension, pos } => {
            let level = host.level(&dimension)?;
            let entity = host.block_entity(level, pos)?;
            let data = entity.data(&*host)?;
            match field(&data, PORTABLE_DISK_KEY) {
                Some(Tag::Compound(disk)) if !disk.is_empty() => disk.clone(),
                _ => return None,
            }
        }
    };
    ItemStack::from_nbt(&*host, &saved)
}

/// The energy a portable grid's buffer holds, from the same place its disk is.
fn portable_stored(host: &mut dyn ServerHost, uuid: u128, holder: &Holder) -> Option<u32> {
    match holder {
        Holder::Hand(hand) => {
            let stack = ItemPlace::PlayerHand {
                player: uuid,
                hand: *hand,
            }
            .stack(host);
            Some(stack.map_or(0, |stack| battery_of(&stack)))
        }
        Holder::Block { dimension, pos } => {
            let level = host.level(dimension)?;
            level
                .capability(host, &ENERGY, *pos, None)
                .map(|handler| handler.amount(host))
        }
    }
}

/// Save the holder's disk (or none) inside the caller's transaction.
fn write_holder(
    host: &mut dyn ServerHost,
    uuid: u128,
    holder: Holder,
    disk: Option<&ItemStack>,
) -> Result<(), DiskRefusal> {
    match holder {
        Holder::Hand(hand) => {
            let player = host.player(uuid).ok_or(DiskRefusal::WriteRefused)?;
            let slot = held_slot(&*host, &player, hand).ok_or(DiskRefusal::WriteRefused)?;
            let stack = ItemPlace::PlayerHand { player: uuid, hand }
                .stack(host)
                .ok_or(DiskRefusal::WriteRefused)?;
            let mut changed = stack;
            match disk {
                Some(disk) => {
                    let saved = disk.to_nbt(&*host).ok_or(DiskRefusal::WriteRefused)?;
                    changed
                        .set(&PortableDiskComponent, saved)
                        .map_err(|_| DiskRefusal::WriteRefused)?;
                }
                None => changed.remove(&PortableDiskComponent),
            }
            player
                .set_inventory_slot(host, slot, Some(changed))
                .map_err(|_| DiskRefusal::WriteRefused)
        }
        Holder::Block { dimension, pos } => {
            let level = host.level(&dimension).ok_or(DiskRefusal::WriteRefused)?;
            let entity = host
                .block_entity(level, pos)
                .ok_or(DiskRefusal::WriteRefused)?;
            let value = match disk {
                Some(disk) => Tag::Compound(disk.to_nbt(&*host).ok_or(DiskRefusal::WriteRefused)?),
                None => Tag::Compound(Compound::new()),
            };
            let mut payload = Compound::new();
            payload.insert(PORTABLE_DISK_KEY.into(), value);
            entity
                .merge_data(host, payload)
                .map_err(|_| DiskRefusal::WriteRefused)?;
            Ok(())
        }
    }
}

/// Pay one portable-grid use from the holder's own buffer: the item's energy
/// component or the block's energy capability, in one transaction.
fn pay_portable(
    host: &mut dyn ServerHost,
    uuid: u128,
    holder: Holder,
    used: PortableUse,
) -> Result<u32, Refusal> {
    match holder {
        Holder::Hand(hand) => pay_portable_item(host, uuid, hand, used),
        Holder::Block { dimension, pos } => pay_portable_block(host, &dimension, pos, used),
    }
}

/// The item form's payment: the same shape as the wireless grid's, over the
/// portable grid's own component buffer.
fn pay_portable_item(
    host: &mut dyn ServerHost,
    uuid: u128,
    hand: Hand,
    used: PortableUse,
) -> Result<u32, Refusal> {
    let cost = used.cost();
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    let Some(handler) = place.capability(host, &ITEM_ENERGY) else {
        return Err(Refusal::NoItemEnergy { stored: 0, cost });
    };
    let stored = handler.amount(host);
    let left = runtime::charge_portable_item(stored, used)?;
    let took = host
        .transaction(|host, tx| {
            Ok::<u32, mod_api::PlayerDataRefusal>(handler.extract(host, tx, cost))
        })
        .unwrap_or(0);
    if took == cost {
        Ok(left)
    } else {
        Err(Refusal::NoItemEnergy { stored, cost })
    }
}

/// The block form's payment: the block's own capability buffer.
fn pay_portable_block(
    host: &mut dyn ServerHost,
    dimension: &str,
    pos: [i32; 3],
    used: PortableUse,
) -> Result<u32, Refusal> {
    let cost = used.cost();
    let Some(level) = host.level(dimension) else {
        return Err(Refusal::NoEnergy {
            stored: 0,
            usage: cost,
        });
    };
    let Some(handler) = level.capability(host, &ENERGY, pos, None) else {
        return Err(Refusal::NoEnergy {
            stored: 0,
            usage: cost,
        });
    };
    let stored = handler.amount(host);
    let left = runtime::charge_portable_block(stored, used)?;
    let took = host
        .transaction(|host, tx| {
            Ok::<u32, mod_api::PlayerDataRefusal>(handler.extract(host, tx, cost))
        })
        .unwrap_or(0);
    if took == cost {
        Ok(left)
    } else {
        Err(Refusal::NoEnergy {
            stored,
            usage: cost,
        })
    }
}

/// The disk component: one storage disk saved as its item NBT.
struct PortableDiskComponent;

impl Component for PortableDiskComponent {
    type Value = Compound;

    fn id(&self) -> &str {
        PORTABLE_DISK_COMPONENT
    }

    fn decode(&self, value: &Tag) -> Option<Compound> {
        match value {
            Tag::Compound(disk) if !disk.is_empty() => Some(disk.clone()),
            _ => None,
        }
    }

    fn encode(&self, value: Compound) -> Tag {
        Tag::Compound(value)
    }
}

/// Open a portable grid's 9x6 menu (slot 0 the disk, 1..53 the view), paying
/// its 5 FE open first.
fn open_portable_menu(host: &mut dyn ServerHost, uuid: u128, holder: Holder) {
    if let Err(refusal) = pay_portable(host, uuid, holder.clone(), PortableUse::Open) {
        tell(host, uuid, &format!("Portable grid: refused ({refusal})."));
        return;
    }
    let items: Vec<Option<ItemStack>> = vec![None; GRID_SLOTS];
    let opened = host.open_menu(
        uuid,
        PORTABLE_GRID_ROWS,
        Text::literal(PORTABLE_GRID_TITLE),
        items.clone(),
        MenuReplace::InPlace,
    );
    let Ok(Some(window)) = opened else {
        tell(host, uuid, "The portable grid could not open a menu.");
        return;
    };
    let stored = portable_stored(host, uuid, &holder).unwrap_or(0);
    with_core(|core| {
        core.menus.insert(
            (uuid, window),
            OpenGrid::Portable {
                holder,
                view: items,
                stored,
            },
        );
    });
    refresh_portable(host, uuid, window);
}

/// Rewrite a portable grid's menu from its disk: the disk in slot 0, its
/// contents (at most 53 entries) in the rest. Nothing is sent when unchanged.
fn refresh_portable(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    let Some(OpenGrid::Portable {
        holder,
        view,
        stored: known,
    }) = with_core(|core| core.menus.get(&(uuid, window)).cloned())
    else {
        return;
    };
    let disk = portable_disk(host, uuid, holder.clone());
    let live = portable_stored(host, uuid, &holder);
    let stored = live.unwrap_or(known);
    let entries = match &disk {
        Some(stack) if runtime::portable_active(true, stored) => {
            let read = read_disk(&*host, stack);
            view_with(
                &[read],
                &[],
                "",
                PORTABLE_VIEW_SLOTS,
                |entry| host.max_stack_size(entry.stack().item()).unwrap_or(64),
                |key| item_tag_names(host, key),
            )
        }
        _ => Vec::new(),
    };
    let mut items: Vec<Option<ItemStack>> = vec![None; GRID_SLOTS];
    items[0] = disk.clone();
    for (slot, entry) in items[1..].iter_mut().zip(entries.iter()) {
        *slot = Some(entry.stack().clone());
    }
    if view == items {
        return;
    }
    match host.menu_set_items(uuid, window, items.clone()) {
        Ok(()) => {
            with_core(|core| {
                if let Some(OpenGrid::Portable { view, stored, .. }) =
                    core.menus.get_mut(&(uuid, window))
                {
                    *view = items;
                    if let Some(live) = live {
                        *stored = live;
                    }
                }
            });
        }
        Err(refusal) => {
            // Kept as a chat line: a refused update must not be recorded as sent.
            tell(
                host,
                uuid,
                &format!("Portable grid: the menu did not update ({refusal:?})."),
            );
        }
    }
}

/// The portable grid item: use opens its own view; sneak-use on a block lets
/// the placement run, which is the block form.
struct PortableGrid;

#[mod_api::horizon_part]
impl ItemPart for PortableGrid {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.stack.item() != keys().portable_grid_item {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        open_portable_menu(host, event.player, Holder::Hand(event.hand));
        Some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if event.stack.item() != keys().portable_grid_item {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        // A click on a portable grid block is that block's own menu, opened by
        // the block hook: the item must not open a second one over it.
        if kind_at(host, event.pos) == Some(Kind::PortableGrid) {
            return Some(InteractionResult::Success);
        }
        // Sneak-use is the placement (upstream's `PortableGridBlockItem.useOn`).
        let sneaking = host
            .player(event.player)
            .and_then(|player| player.entity().is_shift_key_down(host))
            .unwrap_or(false);
        if sneaking {
            return None;
        }
        open_portable_menu(host, event.player, Holder::Hand(event.hand));
        Some(InteractionResult::Success)
    }

    /// A placed portable grid takes back the disk and the energy its item
    /// carried (upstream applies the item's block entity data to the block).
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        if event.stack.item() != keys().portable_grid_item {
            return;
        }
        let disk = event.stack.get(&PortableDiskComponent);
        let energy = event.stack.get(&Battery).unwrap_or(0);
        if disk.is_none() && energy == 0 {
            return;
        }
        let Some(level) = event
            .placer
            .and_then(|player| player.level(&*host))
            .or_else(|| host.level(host.dimension()))
        else {
            return;
        };
        let pos = event.pos;
        let Some(entity) = host.block_entity(level, pos) else {
            return;
        };
        let mut payload = Compound::new();
        payload.insert(
            PORTABLE_DISK_KEY.into(),
            Tag::Compound(disk.unwrap_or_default()),
        );
        payload.insert(
            ENERGY_KEY.into(),
            Tag::Int(i32::try_from(energy).unwrap_or(0)),
        );
        if entity.merge_data(host, payload).is_err() {
            return;
        }
        // The payload is the placed unit's; survival needs no write (the engine
        // takes that unit), creative strips it only when it was the whole stack.
        let count = event.stack.count();
        if runtime::placed_hand(true, count) == runtime::PlacedHand::StripPlaced
            && let Some(player) = event.placer
            && let Some(slot) = hand_holding(host, &player, event.stack)
        {
            let mut stripped = event.stack.clone();
            stripped.remove(&PortableDiskComponent);
            stripped.remove(&Battery);
            let _ = host.transaction(|host, _tx| {
                player.set_inventory_slot(host, slot, Some(stripped.clone()))
            });
        }
    }
}

/// The in-world portable grid's tick: its `active` state is the disk and the
/// energy its buffer holds.
fn portable_tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut ModBlockEntityView<'_>) {
    let has_disk = matches!(field(&entity.nbt, PORTABLE_DISK_KEY), Some(Tag::Compound(disk)) if !disk.is_empty());
    let stored = match field(&entity.nbt, ENERGY_KEY) {
        Some(Tag::Int(stored)) => u32::try_from(*stored).unwrap_or(0),
        _ => 0,
    };
    let active = runtime::portable_active(has_disk, stored);
    // The energy capability cannot answer at ServerTickStart (no level in
    // place), so the open views learn the buffer from the block's own tick.
    with_core(|core| {
        for open in core.menus.values_mut() {
            if let OpenGrid::Portable {
                holder: Holder::Block { pos: at, .. },
                stored: known,
                ..
            } = open
                && *at == pos
            {
                *known = stored;
            }
        }
    });
    let key = (host.dimension().to_owned(), pos);
    let previous = with_core(|core| core.active.insert(key, active));
    if previous != Some(active) {
        host.set_block_property(pos, "active", if active { "true" } else { "false" });
    }
}

// --- the crafting grid (slice 27) -----------------------------------------

/// The matrix the crafting grid's block entity holds: its first nine container
/// slots (upstream's `RecipeMatrixContainer`, saved with the block).
fn matrix_of(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    slots: usize,
) -> Vec<Option<ItemStack>> {
    let mut matrix = vec![None; slots];
    let Some(entity) = host.block_entity(level, pos) else {
        return matrix;
    };
    for (slot, cell) in matrix.iter_mut().enumerate() {
        *cell = entity.item_slot(&*host, slot as u32).ok().flatten();
    }
    matrix
}

/// One matrix cell as a place: strict, so a click on it can never spill into
/// its neighbours.
fn matrix_place(level: LevelRef, pos: [i32; 3], cell: usize) -> ItemPlace {
    ItemPlace::Strict(Box::new(ItemPlace::BlockEntity {
        level,
        pos,
        side: None,
        slot: cell,
    }))
}

/// The recipe the matrix matches now, through the engine's own crafting
/// matcher (`LevelRef::recipe_for`): it never consumes the input.
fn crafting_match(
    host: &mut dyn ServerHost,
    level: LevelRef,
    matrix: &[Option<ItemStack>],
) -> Option<RecipeMatch> {
    let kind = Identifier::parse("minecraft:crafting").ok()?;
    let input = RecipeInput::Crafting {
        width: 3,
        height: 3,
        slots: matrix.to_vec(),
    };
    level.recipe_for(&*host, &kind, &input).ok().flatten()
}

/// Open a crafting grid's 9x6 menu: the block's matrix, the result it matches
/// and the network view.
fn open_crafting_menu(host: &mut dyn ServerHost, uuid: u128, dimension: String, pos: [i32; 3]) {
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let matrix = matrix_of(host, level, pos, runtime::CRAFTING_MATRIX);
    let mut items: Vec<Option<ItemStack>> = vec![None; GRID_SLOTS];
    for (slot, stack) in items.iter_mut().zip(matrix.iter()) {
        *slot = stack.clone();
    }
    let opened = host.open_menu(
        uuid,
        CRAFTING_GRID_ROWS,
        Text::literal(CRAFTING_GRID_TITLE),
        items.clone(),
        MenuReplace::InPlace,
    );
    let Ok(Some(window)) = opened else {
        tell(host, uuid, "The crafting grid could not open a menu.");
        return;
    };
    with_core(|core| {
        core.menus.insert(
            (uuid, window),
            OpenGrid::Crafting {
                dimension,
                pos,
                shown: items,
            },
        );
    });
    refresh_crafting(host, uuid, window);
}

/// Rewrite a crafting grid's menu from the block's matrix and the network: the
/// matrix in 0..8, the result it matches in slot 9, the view after. Nothing is
/// sent when the contents did not change.
fn refresh_crafting(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    let Some(OpenGrid::Crafting {
        dimension,
        pos,
        shown,
    }) = with_core(|core| core.menus.get(&(uuid, window)).cloned())
    else {
        return;
    };
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let matrix = matrix_of(host, level, pos, runtime::CRAFTING_MATRIX);
    let net = network_in(host, level, pos);
    let online = net.online();
    // The view and the result show only while the block can pay its 14 FE/tick
    // (upstream's `calculateActive`). The energy capability cannot answer at
    // `ServerTickStart` (the portable grid's defect 4), so this reads the
    // block's own last tick decision instead of the live buffer.
    let powered = online
        && with_core(|core| {
            core.active
                .get(&(dimension.clone(), pos))
                .copied()
                .unwrap_or(false)
        });
    let (items, promised) = {
        let disks = storages(host, level, &net).disks();
        let held = promises_elsewhere(&net, &dimension, Place::CraftingGrid(pos));
        let filter = with_core(|core| {
            core.filters
                .get(&(dimension.clone(), pos))
                .cloned()
                .unwrap_or_default()
        });
        let entries = if powered {
            view_with(
                &disks,
                &held,
                &filter,
                runtime::CRAFTING_VIEW_SLOTS,
                |stack| host.max_stack_size(stack.stack().item()).unwrap_or(64),
                |key| item_tag_names(&*host, key),
            )
        } else {
            Vec::new()
        };
        let mut items: Vec<Option<ItemStack>> = vec![None; GRID_SLOTS];
        for (slot, stack) in items.iter_mut().zip(matrix.iter()) {
            *slot = stack.clone();
        }
        if powered {
            items[runtime::CRAFTING_RESULT] =
                crafting_match(host, level, &matrix).map(|found| found.output);
        }
        let mut promised = Vec::new();
        for (index, entry) in entries.into_iter().enumerate() {
            let stack = entry.owned();
            promised.push((resource_key(&*host, &stack), stack.count()));
            items[runtime::crafting_view_slot(index)] = Some(stack);
        }
        (items, promised)
    };
    with_core(|core| {
        core.promises.record(
            ViewKey::new(&dimension, net.anchor(), Place::CraftingGrid(pos)),
            promised,
        );
    });
    if shown == items {
        return;
    }
    match host.menu_set_items(uuid, window, items.clone()) {
        Ok(()) => with_core(|core| {
            if let Some(OpenGrid::Crafting { shown, .. }) = core.menus.get_mut(&(uuid, window)) {
                *shown = items;
            }
        }),
        Err(refusal) => {
            // Kept as a chat line: a refused update must not be recorded as sent.
            tell(
                host,
                uuid,
                &format!("Crafting grid: the menu did not update ({refusal:?})."),
            );
        }
    }
}

/// A click in a crafting grid's menu.
fn click_crafting(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    uuid: u128,
    window: i32,
    menu: MenuRef,
    slot: usize,
) {
    let Some(OpenGrid::Crafting {
        dimension,
        pos,
        shown,
    }) = with_core(|core| core.menus.get(&(uuid, window)).cloned())
    else {
        return;
    };
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let view: Vec<Option<ItemStack>> = shown.clone();
    match menu.slot_backing(host, slot) {
        Some(MenuSlotBacking::Native(index)) => match runtime::craft_slot(index) {
            CraftSlot::Matrix(cell) => cell_click(host, event, uuid, menu, level, pos, cell),
            CraftSlot::Result => result_click(host, event, uuid, window, menu, level, pos),
            CraftSlot::View(entry) => network_click(
                host,
                event,
                uuid,
                window,
                menu,
                slot,
                Some(runtime::crafting_view_slot(entry)),
                &view,
                level,
                pos,
            ),
            CraftSlot::Outside => {}
        },
        Some(MenuSlotBacking::Player(_)) => network_click(
            host, event, uuid, window, menu, slot, None, &view, level, pos,
        ),
        _ => {}
    }
    refresh_crafting(host, uuid, window);
}

/// A click on one plain container cell (the crafting matrix's nine, or the
/// processing input and output cells): the player's cursor rules on the block
/// entity's own slot, or a quick move into the player's inventory.
fn cell_click(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    uuid: u128,
    menu: MenuRef,
    level: LevelRef,
    pos: [i32; 3],
    cell: usize,
) {
    let place = matrix_place(level, pos, cell);
    let carried = menu.carried(host).flatten();
    if event.mode == 1 {
        // A quick move takes the cell to the player's inventory.
        moved(host, |host, tx| {
            let Some(stack) = place.stack(host) else {
                return 0;
            };
            let resource = ItemResource::of(&stack);
            let Some(player) = host.player(uuid) else {
                return 0;
            };
            let into = player.entity().capability(host, &mod_api::ENTITY_ITEMS, ());
            let went = into.map_or(0, |handler| {
                handler.insert_any(host, tx, &resource, stack.count())
            });
            if went > 0 {
                let _ = place.extract(host, tx, &resource, went);
            }
            went
        });
        return;
    }
    let slot_stack = place.stack(host);
    let cursor = cursor_against(&*host, &carried, slot_stack.as_ref());
    let how = runtime::inventory_click(slot_stack.is_some(), cursor, u8::from(event.button == 1));
    let _ = host.transaction(|host, tx| {
        Ok::<u32, DiskRefusal>(cursor_move(host, tx, menu, &place, how, &carried))
    });
}

/// The cursor's move against one plain slot (`CursorMove`), in `tx`.
fn cursor_move(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    menu: MenuRef,
    target: &ItemPlace,
    how: runtime::CursorMove,
    carried: &Option<ItemStack>,
) -> u32 {
    let cursor = ItemPlace::PlayerCursor { menu };
    match how {
        runtime::CursorMove::Nothing => 0,
        runtime::CursorMove::Take { half } => {
            let amount = match (half, carried) {
                (false, _) => u32::MAX,
                (true, Some(stack)) => stack.count().div_ceil(2),
                (true, None) => 1,
            };
            move_between(host, tx, target, &cursor, amount)
        }
        runtime::CursorMove::Place { one } => {
            let Some(stack) = carried else {
                return 0;
            };
            let amount = if one { 1 } else { stack.count() };
            move_between(host, tx, &cursor, target, amount)
        }
        runtime::CursorMove::Merge { one } => {
            let Some(stack) = carried else {
                return 0;
            };
            let max = host.max_stack_size(stack.item()).unwrap_or(64);
            let held = target.stack(host).map_or(0, |stack| stack.count());
            let room = if one { 1 } else { max.saturating_sub(held) };
            if room == 0 {
                return 0;
            }
            move_between(host, tx, &cursor, target, room)
        }
        runtime::CursorMove::Swap => swap_between(host, tx, &cursor, target),
    }
}

/// A click on the result slot: match the matrix, take one (or many on a quick
/// move), paying each occupied cell from itself or from the network.
fn result_click(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    uuid: u128,
    _window: i32,
    menu: MenuRef,
    level: LevelRef,
    pos: [i32; 3],
) {
    let quick = event.mode == 1;
    let matrix = matrix_of(host, level, pos, runtime::CRAFTING_MATRIX);
    let Some(first) = crafting_match(host, level, &matrix) else {
        return;
    };
    let output_key = resource_key(&*host, &first.output);
    let carried = menu.carried(host).flatten();
    let cursor_key = carried
        .as_ref()
        .map(|stack| (resource_key(&*host, stack), stack.count()));
    let max = host.max_stack_size(first.output.item()).unwrap_or(64);
    let decision = runtime::result_take(
        cursor_key
            .as_ref()
            .map(|(key, count)| (key.as_str(), *count)),
        (&output_key, first.output.count()),
        max,
        quick,
    );
    if decision == ResultTake::Refuse {
        return;
    }
    let net = network_in(host, level, pos);
    let storages = storages(host, level, &net);
    let mut disks = storages.disks();
    stamp(host, &mut disks);
    let mut crafted = 0;
    loop {
        let matrix = matrix_of(host, level, pos, runtime::CRAFTING_MATRIX);
        let Some(found) = crafting_match(host, level, &matrix) else {
            break;
        };
        if resource_key(&*host, &found.output) != output_key {
            break;
        }
        let done = host.transaction(|host, tx| {
            if !consume_matrix(host, tx, level, pos, &matrix, &found, &mut disks, uuid) {
                return Err(DiskRefusal::WriteRefused);
            }
            let resource = ItemResource::of(&found.output);
            let delivered = if quick {
                let Some(player) = host.player(uuid) else {
                    return Err(DiskRefusal::WriteRefused);
                };
                player
                    .entity()
                    .capability(host, &mod_api::ENTITY_ITEMS, ())
                    .map_or(0, |handler| {
                        handler.insert_any(host, tx, &resource, found.output.count())
                    })
            } else {
                menu.cursor()
                    .insert(host, tx, &resource, found.output.count())
            };
            if delivered == 0 {
                return Err(DiskRefusal::WriteRefused);
            }
            let dimension = host.dimension().to_owned();
            storages.write_back(host, tx, level, &dimension, &disks);
            Ok(delivered)
        });
        match done {
            Ok(delivered) => crafted += delivered,
            Err(_) => break,
        }
        if !quick || crafted >= max {
            break;
        }
    }
}

/// Consume one item per occupied matrix cell for one craft: the cell itself,
/// or the network when the cell holds exactly one and the network has it
/// (upstream `CraftingGridResultSlot.doTake`). A cell with a remainder always
/// pays from itself and gets its remainder back.
#[expect(
    clippy::too_many_arguments,
    reason = "the craft's state is read once, and grouping it would invent a type for one call"
)]
fn consume_matrix(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    level: LevelRef,
    pos: [i32; 3],
    matrix: &[Option<ItemStack>],
    found: &RecipeMatch,
    disks: &mut [Disk<Net>],
    uuid: u128,
) -> bool {
    for (cell, stack) in matrix.iter().enumerate().take(runtime::CRAFTING_MATRIX) {
        let Some(stack) = stack.as_ref() else {
            continue;
        };
        let place = matrix_place(level, pos, cell);
        let resource = ItemResource::of(stack);
        let key = resource_key(&*host, stack);
        let remainder = found.remainders.get(cell).and_then(|rest| rest.clone());
        let took = if remainder.is_some() {
            place.extract(host, tx, &resource, 1) == 1
        } else {
            match runtime::craft_take(stack.count(), runtime::amount(disks, &key) > 0) {
                CraftTake::Network => extract(disks, &key, 1).is_some(),
                CraftTake::Matrix => place.extract(host, tx, &resource, 1) == 1,
            }
        };
        if !took {
            return false;
        }
        let Some(remainder) = remainder else {
            continue;
        };
        let after = place.stack(host);
        let after_key = after.as_ref().map(|held| resource_key(&*host, held));
        let rest = ItemResource::of(&remainder);
        let key = resource_key(&*host, &remainder);
        match runtime::remainder_route(after_key.as_deref(), &key) {
            RemainderRoute::Slot | RemainderRoute::Merge => {
                if place.insert(host, tx, &rest, remainder.count()) != remainder.count() {
                    return false;
                }
            }
            RemainderRoute::Inventory => {
                let Some(player) = host.player(uuid) else {
                    return false;
                };
                let went = player
                    .entity()
                    .capability(host, &mod_api::ENTITY_ITEMS, ())
                    .map_or(0, |handler| {
                        handler.insert_any(host, tx, &rest, remainder.count())
                    });
                if went != remainder.count() {
                    // Nowhere to keep it: refuse the craft rather than lose it
                    // (upstream drops it; no carried recipe has a remainder).
                    return false;
                }
            }
        }
    }
    true
}

/// A click on a view or player-inventory slot of a crafting grid's menu: the
/// same plans the storage grid's menu uses.
#[expect(
    clippy::too_many_arguments,
    reason = "the click's fields are read once, and grouping them would invent a type for one call"
)]
fn network_click(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    uuid: u128,
    _window: i32,
    menu: MenuRef,
    slot: usize,
    view_slot: Option<usize>,
    view: &[Option<ItemStack>],
    level: LevelRef,
    pos: [i32; 3],
) {
    let net = network_in(host, level, pos);
    let storages = storages(host, level, &net);
    let mut disks = storages.disks();
    stamp(host, &mut disks);
    let carried = menu.carried(host).flatten();
    let slot_has = match view_slot {
        Some(index) => view.get(index).is_some_and(Option::is_some),
        None => menu.slot(host, slot).flatten().is_some(),
    };
    let region = if view_slot.is_some() {
        Region::View
    } else {
        Region::Inventory
    };
    let cursor = cursor_shape(host, &carried, view_slot, view);
    let plan = plan_click(
        region,
        slot_has,
        cursor,
        u8::from(event.button == 1),
        event.mode == 1,
    );
    let click = Click {
        player: uuid,
        menu,
        region,
        slot,
        view_slot,
        carried: carried.as_ref(),
    };
    let moved = apply_plan(host, &click, &plan, &mut disks);
    if moved {
        let _ = host.transaction(|host, tx| {
            let dimension = host.dimension().to_owned();
            storages.write_back(host, tx, level, &dimension, &disks);
            Ok::<(), mod_api::PlayerDataRefusal>(())
        });
    }
}

/// The cursor seen against one plain slot's stack.
fn cursor_against(
    host: &dyn Host,
    carried: &Option<ItemStack>,
    slot_stack: Option<&ItemStack>,
) -> Cursor {
    let Some(carried) = carried else {
        return Cursor::Empty;
    };
    let Some(slot_stack) = slot_stack else {
        return Cursor::Other;
    };
    if resource_key(host, carried) != resource_key(host, slot_stack) {
        return Cursor::Other;
    }
    let max = host.max_stack_size(slot_stack.item()).unwrap_or(64);
    Cursor::Same {
        room: max.saturating_sub(slot_stack.count()),
    }
}

/// The crafting grid's tick: pay its 14 FE/tick while the network is online and
/// set the block's `active` (the open menus are refreshed by the server tick).
fn crafting_tick(host: &mut dyn ServerHost, pos: [i32; 3], _entity: &mut ModBlockEntityView<'_>) {
    let dimension = host.dimension().to_owned();
    let net = network_at(host, pos);
    let online = net.online();
    let level = host.level(host.dimension());
    let mut works = false;
    if online && let Some(level) = level {
        works = pay(
            host,
            level,
            &net,
            runtime::usage(Kind::CraftingGrid, Fit::default(), 0),
        );
    }
    let key = (dimension, pos);
    let previous = with_core(|core| core.active.insert(key, works));
    if previous != Some(works) {
        host.set_block_property(pos, "active", if works { "true" } else { "false" });
    }
}

/// The crafting grid's own info line: its matrix and the result it matches.
fn crafting_info(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let matrix = matrix_of(host, level, pos, runtime::CRAFTING_MATRIX);
    let filled = matrix.iter().flatten().count();
    let result = crafting_match(host, level, &matrix)
        .map(|found| {
            format!(
                "{} x{}",
                found.output.item().id(&*host),
                found.output.count()
            )
        })
        .unwrap_or_else(|| "none".to_owned());
    feedback(
        host,
        &format!(
            "Crafting grid at {},{},{}: {filled} matrix items, result {result}",
            pos[0], pos[1], pos[2]
        ),
    );
}

// --- the pattern grid (slice 28) ------------------------------------------

/// The pattern input and output slots, from the block container (menu slots
/// 10 and 11 in both layouts).
fn pattern_slots(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> (Option<ItemStack>, Option<ItemStack>) {
    let Some(entity) = host.block_entity(level, pos) else {
        return (None, None);
    };
    (
        entity
            .item_slot(&*host, runtime::PATTERN_INPUT as u32)
            .ok()
            .flatten(),
        entity
            .item_slot(&*host, runtime::PATTERN_OUTPUT as u32)
            .ok()
            .flatten(),
    )
}

/// The pattern grid's type, from its block state property (crafting when
/// unset - the declaration's default).
fn pattern_type(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> runtime::PatternType {
    level
        .block_property(host, pos, PATTERN_TYPE_PROPERTY)
        .as_deref()
        .and_then(runtime::PatternType::from_name)
        .unwrap_or(runtime::PatternType::Crafting)
}

/// The menu slots of a pattern grid's pattern input and output for `pattern`.
fn pattern_layout(pattern: runtime::PatternType) -> (usize, usize) {
    match pattern {
        runtime::PatternType::Crafting => (runtime::PATTERN_INPUT, runtime::PATTERN_OUTPUT),
        runtime::PatternType::Processing => (
            runtime::PROCESSING_PATTERN_INPUT,
            runtime::PROCESSING_PATTERN_OUTPUT,
        ),
    }
}

/// `count` block container cells from `base` on.
fn cells_of(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    base: usize,
    count: usize,
) -> Vec<Option<ItemStack>> {
    let mut cells = vec![None; count];
    let Some(entity) = host.block_entity(level, pos) else {
        return cells;
    };
    for (index, cell) in cells.iter_mut().enumerate() {
        *cell = entity
            .item_slot(&*host, (base + index) as u32)
            .ok()
            .flatten();
    }
    cells
}

/// What the pattern input holds: a pattern item is blank or encoded by its
/// component; anything else reads empty.
fn pattern_held(input: Option<&ItemStack>) -> runtime::PatternHeld {
    match input {
        Some(stack) if stack.item() == keys().pattern_item => {
            if stack.get(&PatternComponent).is_some() {
                runtime::PatternHeld::Encoded
            } else {
                runtime::PatternHeld::Blank
            }
        }
        _ => runtime::PatternHeld::Empty,
    }
}

/// The pattern cell a container stack makes: its id and count.
fn pattern_cell(host: &dyn Host, stack: &ItemStack) -> runtime::PatternCell {
    runtime::PatternCell::new(stack.item().id(host), stack.count())
}

/// Container cells as pattern cells.
fn cells_as_pattern(
    host: &dyn Host,
    stacks: &[Option<ItemStack>],
) -> Vec<Option<runtime::PatternCell>> {
    stacks
        .iter()
        .map(|stack| stack.as_ref().map(|stack| pattern_cell(host, stack)))
        .collect()
}

/// A pattern item carrying `encoded`.
fn encoded_pattern_item(encoded: &runtime::EncodedPattern) -> Option<ItemStack> {
    let mut stack = ItemStack::of(keys().pattern_item);
    stack.set(&PatternComponent, encoded.to_state()).ok()?;
    Some(stack)
}

/// Open a pattern grid's 9x6 menu: the matrix, the result, the pattern
/// input and output and the network view.
fn open_pattern_menu(host: &mut dyn ServerHost, uuid: u128, dimension: String, pos: [i32; 3]) {
    let items: Vec<Option<ItemStack>> = vec![None; GRID_SLOTS];
    let opened = host.open_menu(
        uuid,
        PATTERN_GRID_ROWS,
        Text::literal(PATTERN_GRID_TITLE),
        items.clone(),
        MenuReplace::InPlace,
    );
    let Ok(Some(window)) = opened else {
        tell(host, uuid, "The pattern grid could not open a menu.");
        return;
    };
    with_core(|core| {
        core.menus.insert(
            (uuid, window),
            OpenGrid::Pattern {
                dimension,
                pos,
                shown: items,
            },
        );
    });
    refresh_pattern(host, uuid, window);
}

/// Rewrite a pattern grid's menu from its block's cells, its pattern slots and
/// the network, in the layout of its type: crafting is the matrix in 0..8, the
/// result in 9, the pattern input in 10, the encoded output in 11, the view
/// after; processing is the nine inputs in 0..8, the nine outputs in 9..17,
/// the pattern input in 18, the output in 19, the view after. The encode rule
/// runs first; nothing is sent when the contents did not change.
fn refresh_pattern(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    let Some(OpenGrid::Pattern {
        dimension,
        pos,
        shown,
    }) = with_core(|core| core.menus.get(&(uuid, window)).cloned())
    else {
        return;
    };
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let net = network_in(host, level, pos);
    let online = net.online();
    // The view and the result show only while the block can pay its 14 FE/tick
    // (upstream's `calculateActive`); the block's own last tick decision is the
    // reading (the energy capability cannot answer at `ServerTickStart`).
    let powered = online
        && with_core(|core| {
            core.active
                .get(&(dimension.clone(), pos))
                .copied()
                .unwrap_or(false)
        });
    let pattern = pattern_type(&*host, level, pos);
    pattern_encode(host, level, pos, pattern);
    let (input_slot, output_slot) = pattern_layout(pattern);
    let (items, promised) = {
        let disks = storages(host, level, &net).disks();
        let held = promises_elsewhere(&net, &dimension, Place::PatternGrid(pos));
        let filter = with_core(|core| {
            core.filters
                .get(&(dimension.clone(), pos))
                .cloned()
                .unwrap_or_default()
        });
        let view_slots = GRID_SLOTS - output_slot - 1;
        let entries = if powered {
            view_with(
                &disks,
                &held,
                &filter,
                view_slots,
                |stack| host.max_stack_size(stack.stack().item()).unwrap_or(64),
                |key| item_tag_names(&*host, key),
            )
        } else {
            Vec::new()
        };
        let mut items: Vec<Option<ItemStack>> = vec![None; GRID_SLOTS];
        match pattern {
            runtime::PatternType::Crafting => {
                let matrix = matrix_of(host, level, pos, runtime::PATTERN_MATRIX);
                for (slot, stack) in items.iter_mut().zip(matrix.iter()) {
                    *slot = stack.clone();
                }
                if powered {
                    let matched = crafting_match(host, level, &matrix);
                    items[runtime::PATTERN_RESULT] = matched.map(|found| found.output);
                }
            }
            runtime::PatternType::Processing => {
                let count = runtime::PATTERN_MATRIX;
                let inputs = cells_of(host, level, pos, PROCESSING_INPUT_BASE, count);
                for (index, stack) in inputs.into_iter().enumerate() {
                    items[runtime::PROCESSING_INPUT + index] = stack;
                }
                let outputs = cells_of(host, level, pos, PROCESSING_OUTPUT_BASE, count);
                for (index, stack) in outputs.into_iter().enumerate() {
                    items[runtime::PROCESSING_OUTPUT + index] = stack;
                }
            }
        }
        let (input, output) = pattern_slots(host, level, pos);
        items[input_slot] = input;
        items[output_slot] = output;
        let mut promised = Vec::new();
        for (index, entry) in entries.into_iter().enumerate() {
            let stack = entry.owned();
            promised.push((resource_key(&*host, &stack), stack.count()));
            items[output_slot + 1 + index] = Some(stack);
        }
        (items, promised)
    };
    with_core(|core| {
        core.promises.record(
            ViewKey::new(&dimension, net.anchor(), Place::PatternGrid(pos)),
            promised,
        );
    });
    if shown == items {
        return;
    }
    match host.menu_set_items(uuid, window, items.clone()) {
        Ok(()) => with_core(|core| {
            if let Some(OpenGrid::Pattern { shown, .. }) = core.menus.get_mut(&(uuid, window)) {
                *shown = items;
            }
        }),
        Err(refusal) => {
            tell(
                host,
                uuid,
                &format!("Pattern grid: the menu did not update ({refusal:?})."),
            );
        }
    }
}

/// The encode half of the pattern grid's rule (upstream
/// `PatternGridBlockEntity.createPattern`): a blank pattern in the input, an
/// empty output and a ready layout write the encoded pattern to the output and
/// consume the blank. Crafting encodes the matrix and the result it matches;
/// processing encodes the nine input and nine output cells, both non-empty.
/// The cells stay the template.
fn pattern_encode(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    pattern: runtime::PatternType,
) {
    let (input, output) = pattern_slots(host, level, pos);
    let held = pattern_held(input.as_ref());
    let encoded = match pattern {
        runtime::PatternType::Crafting => {
            let matrix = matrix_of(host, level, pos, runtime::PATTERN_MATRIX);
            let matched = crafting_match(host, level, &matrix);
            let ready = matched.is_some();
            let action = runtime::pattern_action(held, output.is_none(), ready);
            if action != runtime::PatternAction::Encode {
                return;
            }
            let Some(found) = matched else {
                return;
            };
            let cells = cells_as_pattern(&*host, &matrix);
            let output_cell = pattern_cell(&*host, &found.output);
            runtime::EncodedPattern::encode(&cells, output_cell)
        }
        runtime::PatternType::Processing => {
            let count = runtime::PATTERN_MATRIX;
            let inputs = cells_of(host, level, pos, PROCESSING_INPUT_BASE, count);
            let outputs = cells_of(host, level, pos, PROCESSING_OUTPUT_BASE, count);
            let filled_in = inputs.iter().any(Option::is_some);
            let filled_out = outputs.iter().any(Option::is_some);
            let ready = filled_in && filled_out;
            let action = runtime::pattern_action(held, output.is_none(), ready);
            if action != runtime::PatternAction::Encode {
                return;
            }
            let inputs = cells_as_pattern(&*host, &inputs);
            let outputs = cells_as_pattern(&*host, &outputs);
            runtime::EncodedPattern::encode_processing(&inputs, &outputs)
        }
    };
    let Some(encoded) = encoded else {
        return;
    };
    let Some(pattern_item) = encoded_pattern_item(&encoded) else {
        return;
    };
    // Consume one blank pattern; a stack of one leaves the slot empty.
    let left = match input {
        Some(mut stack) if stack.count() > 1 => {
            let next = stack.count() - 1;
            if stack.set_count(next).is_err() {
                return;
            }
            Some(stack)
        }
        Some(_) => None,
        None => return,
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let _ = host.transaction(|host, tx| {
        entity
            .set_item_slot(host, tx, runtime::PATTERN_INPUT as u32, left.clone())
            .map_err(|_| DiskRefusal::WriteRefused)?;
        entity
            .set_item_slot(
                host,
                tx,
                runtime::PATTERN_OUTPUT as u32,
                Some(pattern_item.clone()),
            )
            .map_err(|_| DiskRefusal::WriteRefused)?;
        Ok::<(), DiskRefusal>(())
    });
}

/// A click in a pattern grid's menu.
fn click_pattern(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    uuid: u128,
    window: i32,
    menu: MenuRef,
    slot: usize,
) {
    let Some(OpenGrid::Pattern {
        dimension,
        pos,
        shown,
    }) = with_core(|core| core.menus.get(&(uuid, window)).cloned())
    else {
        return;
    };
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let view: Vec<Option<ItemStack>> = shown.clone();
    let pattern = pattern_type(&*host, level, pos);
    let (_, output_slot) = pattern_layout(pattern);
    match menu.slot_backing(host, slot) {
        Some(MenuSlotBacking::Native(index)) => {
            let mapped = match pattern {
                runtime::PatternType::Crafting => runtime::pattern_slot(index),
                runtime::PatternType::Processing => runtime::processing_slot(index),
            };
            match mapped {
                runtime::PatternSlot::Matrix(cell) => {
                    cell_click(host, event, uuid, menu, level, pos, cell)
                }
                runtime::PatternSlot::ProcessingInput(cell) => {
                    let slot = PROCESSING_INPUT_BASE + cell;
                    cell_click(host, event, uuid, menu, level, pos, slot)
                }
                runtime::PatternSlot::ProcessingOutput(cell) => {
                    let slot = PROCESSING_OUTPUT_BASE + cell;
                    cell_click(host, event, uuid, menu, level, pos, slot)
                }
                // The result is a preview: upstream's DisabledSlot.
                runtime::PatternSlot::Result => {}
                runtime::PatternSlot::Input => {
                    pattern_input_click(host, event, uuid, menu, level, pos)
                }
                runtime::PatternSlot::Output => {
                    pattern_output_click(host, event, uuid, menu, level, pos)
                }
                runtime::PatternSlot::View(entry) => network_click(
                    host,
                    event,
                    uuid,
                    window,
                    menu,
                    slot,
                    Some(output_slot + 1 + entry),
                    &view,
                    level,
                    pos,
                ),
                runtime::PatternSlot::Outside => {}
            }
        }
        Some(MenuSlotBacking::Player(_)) => network_click(
            host, event, uuid, window, menu, slot, None, &view, level, pos,
        ),
        _ => {}
    }
    refresh_pattern(host, uuid, window);
}

/// A click on the pattern input slot: the cursor rules on the block entity's
/// own slot, and only a pattern item may be placed there.
fn pattern_input_click(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    uuid: u128,
    menu: MenuRef,
    level: LevelRef,
    pos: [i32; 3],
) {
    let place = ItemPlace::Strict(Box::new(ItemPlace::BlockEntity {
        level,
        pos,
        side: None,
        slot: runtime::PATTERN_INPUT,
    }));
    let carried = menu.carried(host).flatten();
    if event.mode == 1 {
        // A quick move takes the pattern to the player's inventory.
        moved(host, |host, tx| {
            let Some(stack) = place.stack(host) else {
                return 0;
            };
            let resource = ItemResource::of(&stack);
            let Some(player) = host.player(uuid) else {
                return 0;
            };
            let into = player.entity().capability(host, &mod_api::ENTITY_ITEMS, ());
            let went = into.map_or(0, |handler| {
                handler.insert_any(host, tx, &resource, stack.count())
            });
            if went > 0 {
                let _ = place.extract(host, tx, &resource, went);
            }
            went
        });
        return;
    }
    // Only a pattern item goes in (upstream's `isValidPattern`); the cursor
    // rules are vanilla's otherwise.
    if let Some(stack) = &carried
        && stack.item() != keys().pattern_item
    {
        return;
    }
    let slot_stack = place.stack(host);
    let cursor = cursor_against(&*host, &carried, slot_stack.as_ref());
    let how = runtime::inventory_click(slot_stack.is_some(), cursor, u8::from(event.button == 1));
    let _ = host.transaction(|host, tx| {
        Ok::<u32, DiskRefusal>(cursor_move(host, tx, menu, &place, how, &carried))
    });
}

/// A click on the pattern output slot: the encoded pattern moves to the
/// cursor or, on a quick move, to the player's inventory.
fn pattern_output_click(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    uuid: u128,
    menu: MenuRef,
    level: LevelRef,
    pos: [i32; 3],
) {
    let place = ItemPlace::Strict(Box::new(ItemPlace::BlockEntity {
        level,
        pos,
        side: None,
        slot: runtime::PATTERN_OUTPUT,
    }));
    let carried = menu.carried(host).flatten();
    if event.mode == 1 {
        moved(host, |host, tx| {
            let Some(stack) = place.stack(host) else {
                return 0;
            };
            let resource = ItemResource::of(&stack);
            let Some(player) = host.player(uuid) else {
                return 0;
            };
            let into = player.entity().capability(host, &mod_api::ENTITY_ITEMS, ());
            let went = into.map_or(0, |handler| {
                handler.insert_any(host, tx, &resource, stack.count())
            });
            if went > 0 {
                let _ = place.extract(host, tx, &resource, went);
            }
            went
        });
        return;
    }
    let slot_stack = place.stack(host);
    let cursor = cursor_against(&*host, &carried, slot_stack.as_ref());
    let how = runtime::inventory_click(slot_stack.is_some(), cursor, u8::from(event.button == 1));
    let _ = host.transaction(|host, tx| {
        Ok::<u32, DiskRefusal>(cursor_move(host, tx, menu, &place, how, &carried))
    });
}

/// The pattern grid's tick: pay its 14 FE/tick while the network is online and
/// set the block's `active` (the open menus are refreshed by the server tick).
fn pattern_tick(host: &mut dyn ServerHost, pos: [i32; 3], _entity: &mut ModBlockEntityView<'_>) {
    let dimension = host.dimension().to_owned();
    let net = network_at(host, pos);
    let online = net.online();
    let level = host.level(host.dimension());
    let mut works = false;
    if online && let Some(level) = level {
        works = pay(
            host,
            level,
            &net,
            runtime::usage(Kind::PatternGrid, Fit::default(), 0),
        );
    }
    let key = (dimension, pos);
    let previous = with_core(|core| core.active.insert(key, works));
    if previous != Some(works) {
        host.set_block_property(pos, "active", if works { "true" } else { "false" });
    }
}

/// The pattern grid's own info line: its cells in the layout of its type and
/// the encoded pattern.
fn pattern_info(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let pattern = pattern_type(&*host, level, pos);
    let (_, output) = pattern_slots(host, level, pos);
    let encoded = output
        .as_ref()
        .and_then(|stack| stack.get(&PatternComponent))
        .and_then(|state| runtime::EncodedPattern::from_state(&state))
        .map(|encoded| encoded.summary())
        .unwrap_or_else(|| "none".to_owned());
    let at = format!("{},{},{}", pos[0], pos[1], pos[2]);
    let line = match pattern {
        runtime::PatternType::Crafting => {
            let matrix = matrix_of(host, level, pos, runtime::PATTERN_MATRIX);
            let filled = matrix.iter().flatten().count();
            format!("Pattern grid at {at}: {filled} matrix items, pattern {encoded}")
        }
        runtime::PatternType::Processing => {
            let count = runtime::PATTERN_MATRIX;
            let inputs = cells_of(host, level, pos, PROCESSING_INPUT_BASE, count);
            let outputs = cells_of(host, level, pos, PROCESSING_OUTPUT_BASE, count);
            let filled_in = inputs.iter().flatten().count();
            let filled_out = outputs.iter().flatten().count();
            let cells = format!("{filled_in} input items, {filled_out} output items");
            format!("Pattern grid at {at}: type processing, {cells}, pattern {encoded}")
        }
    };
    feedback(host, &line);
}

/// What the cursor holds, seen against the resource the click concerns: the
/// stack the clicked view slot shows, or nothing for a slot that shows none.
fn cursor_shape(
    host: &dyn Host,
    carried: &Option<ItemStack>,
    view_slot: Option<usize>,
    view: &[Option<ItemStack>],
) -> Cursor {
    let Some(carried) = carried else {
        return Cursor::Empty;
    };
    let Some(slot_stack) = view_slot
        .and_then(|index| view.get(index))
        .and_then(|slot| slot.as_ref())
    else {
        // An empty view slot takes any cursor as a deposit.
        return Cursor::Other;
    };
    if resource_key(host, carried) != resource_key(host, slot_stack) {
        return Cursor::Other;
    }
    let max = host.max_stack_size(slot_stack.item()).unwrap_or(64);
    Cursor::Same {
        room: max.saturating_sub(slot_stack.count()),
    }
}

/// One click in a wireless grid's menu, as the plan needs it.
struct Click<'a> {
    /// The player who clicked: `menu_clicked` swaps no acting player in.
    player: u128,
    menu: MenuRef,
    /// Which part of the menu it landed on.
    region: Region,
    /// The menu's slot index.
    slot: usize,
    /// The view index, when it landed on one of the view's own slots.
    view_slot: Option<usize>,
    /// What the player carries.
    carried: Option<&'a ItemStack>,
}

/// Do what `plan` says inside one transaction; true when items moved.
fn apply_plan(
    host: &mut dyn ServerHost,
    click: &Click<'_>,
    plan: &Plan,
    disks: &mut [Disk<Net>],
) -> bool {
    apply_plan_committing(host, click, plan, disks, |_, _, _| true)
}

/// `apply_plan`, with `commit` run inside the same transaction that moves the
/// items: a false commit aborts the move. A deposit and the disk it lands in
/// are then written together or not at all (the review rule slice 13 fixed for
/// the drive's insertion).
fn apply_plan_committing(
    host: &mut dyn ServerHost,
    click: &Click<'_>,
    plan: &Plan,
    disks: &mut [Disk<Net>],
    commit: impl FnOnce(&mut dyn ServerHost, &mod_api::Transaction, &[Disk<Net>]) -> bool,
) -> bool {
    let mut commit = Some(commit);
    let mut move_and_commit = |host: &mut dyn ServerHost,
                               tx: &mod_api::Transaction,
                               disks: &[Disk<Net>],
                               moved: u32|
     -> u32 {
        if moved == 0 {
            return 0;
        }
        match commit.take() {
            Some(commit) => {
                if commit(host, tx, disks) {
                    moved
                } else {
                    0
                }
            }
            None => moved,
        }
    };
    let Click {
        player,
        menu,
        region,
        slot,
        view_slot,
        carried,
    } = *click;
    match *plan {
        Plan::Nothing => false,
        Plan::Withdraw { mode, to } => {
            let Some(index) = view_slot else {
                return false;
            };
            let Some(stack) = menu.slot(host, index).flatten() else {
                return false;
            };
            let max = host.max_stack_size(stack.item()).unwrap_or(64);
            let want = runtime::extract_amount(stack.count(), max, mode);
            let key = resource_key(host, &stack);
            match to {
                Destination::Cursor => {
                    let room = match carried {
                        None => max,
                        Some(cursor) if resource_key(host, cursor) == key => {
                            max.saturating_sub(cursor.count())
                        }
                        Some(_) => 0,
                    };
                    let amount = want.min(room);
                    if amount == 0 {
                        return false;
                    }
                    let source = ItemPlace::MenuSlot { menu, slot: index };
                    moved(host, |host, tx| {
                        let moved = move_between(host, tx, &source, &menu.cursor(), amount);
                        move_and_commit(host, tx, disks, moved)
                    })
                }
                Destination::Inventory => moved(host, |host, tx| {
                    let moved = withdraw_to_inventory(host, tx, disks, &key, want, player);
                    move_and_commit(host, tx, disks, moved)
                }),
            }
        }
        Plan::Deposit { mode } => {
            // A quick-moved inventory slot deposits *that* stack, where a view
            // slot deposits the cursor's.
            let source = if region == Region::Inventory {
                ItemPlace::MenuSlot { menu, slot }
            } else {
                menu.cursor()
            };
            let Some(held) = source.stack(host) else {
                return false;
            };
            let max = host.max_stack_size(held.item()).unwrap_or(64);
            let amount = runtime::insert_amount(max, mode).min(held.count());
            if amount == 0 {
                return false;
            }
            moved(host, |host, tx| {
                let moved = deposit_from(host, tx, &source, amount, disks);
                move_and_commit(host, tx, disks, moved)
            })
        }
        Plan::Inventory(how) => match how {
            runtime::CursorMove::Nothing => false,
            runtime::CursorMove::Take { half } => {
                let amount = match (half, carried) {
                    (false, _) => u32::MAX,
                    (true, Some(cursor)) => cursor.count().div_ceil(2),
                    (true, None) => 1,
                };
                let target = ItemPlace::MenuSlot { menu, slot };
                moved(host, |host, tx| {
                    move_between(host, tx, &target, &menu.cursor(), amount)
                })
            }
            runtime::CursorMove::Place { one } => {
                let Some(cursor) = carried else {
                    return false;
                };
                let amount = if one { 1 } else { cursor.count() };
                let target = ItemPlace::MenuSlot { menu, slot };
                moved(host, |host, tx| {
                    move_between(host, tx, &menu.cursor(), &target, amount)
                })
            }
            runtime::CursorMove::Merge { one } => {
                let Some(cursor) = carried else {
                    return false;
                };
                let room = if one {
                    1
                } else {
                    let max = host.max_stack_size(cursor.item()).unwrap_or(64);
                    max.saturating_sub(
                        menu.slot(host, slot)
                            .flatten()
                            .map_or(0, |held| held.count()),
                    )
                };
                if room == 0 {
                    return false;
                }
                let target = ItemPlace::MenuSlot { menu, slot };
                moved(host, |host, tx| {
                    move_between(host, tx, &menu.cursor(), &target, room)
                })
            }
            runtime::CursorMove::Swap => {
                let target = ItemPlace::MenuSlot { menu, slot };
                moved(host, |host, tx| {
                    swap_between(host, tx, &menu.cursor(), &target)
                })
            }
        },
    }
}

/// Run `f` in one transaction and answer whether any item moved.
fn moved(
    host: &mut dyn ServerHost,
    f: impl FnOnce(&mut dyn ServerHost, &mod_api::Transaction) -> u32,
) -> bool {
    host.transaction(|host, tx| Ok::<u32, mod_api::PlayerDataRefusal>(f(host, tx)))
        .is_ok_and(|amount| amount > 0)
}

/// Move up to `amount` of the source's resource from `from` to `to`, inside
/// `tx`; how much moved.
fn move_between(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    from: &ItemPlace,
    to: &ItemPlace,
    amount: u32,
) -> u32 {
    if amount == 0 {
        return 0;
    }
    let Some(resource) = from.resource(host) else {
        return 0;
    };
    let got = from.extract(host, tx, &resource, amount);
    if got == 0 {
        return 0;
    }
    let went = to.insert(host, tx, &resource, got);
    if went < got {
        let _ = from.insert(host, tx, &resource, got - went);
    }
    went
}

/// Exchange what the cursor holds with what a slot holds, inside `tx`.
fn swap_between(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    cursor: &ItemPlace,
    slot: &ItemPlace,
) -> u32 {
    let Some(slot_resource) = slot.resource(host) else {
        return 0;
    };
    let from_slot = slot.extract(host, tx, &slot_resource, u32::MAX);
    if from_slot == 0 {
        return 0;
    }
    let cursor_resource = cursor.resource(host);
    let from_cursor = match &cursor_resource {
        Some(resource) => cursor.extract(host, tx, resource, u32::MAX),
        None => 0,
    };
    let mut back = 0;
    if let Some(resource) = &cursor_resource {
        back = slot.insert(host, tx, resource, from_cursor);
    }
    let into_cursor = cursor.insert(host, tx, &slot_resource, from_slot);
    if back < from_cursor
        && let Some(resource) = &cursor_resource
    {
        let _ = cursor.insert(host, tx, resource, from_cursor - back);
    }
    into_cursor
}

/// Take `want` of `key` off the network and put it in the player's inventory,
/// inside `tx`; how much went. What the inventory cannot take goes back onto
/// the network, as upstream's `TransferHelper.transfer` does.
fn withdraw_to_inventory(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    disks: &mut [Disk<Net>],
    key: &str,
    want: u32,
    player: u128,
) -> u32 {
    let Some(taken) = extract(disks, key, want) else {
        return 0;
    };
    let resource = ItemResource::of(taken.stack());
    let Some(player) = host.player(player) else {
        return 0;
    };
    let went = player
        .entity()
        .capability(host, &mod_api::ENTITY_ITEMS, ())
        .map_or(0, |handler| {
            handler.insert_any(host, tx, &resource, taken.count())
        });
    if went < taken.count() {
        let _ = insert(disks, taken.with_count(taken.count() - went));
    }
    went
}

/// Take `amount` of what `from` holds and put it on the network, inside `tx`;
/// how much went. What the network cannot take stays where it was.
fn deposit_from(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    from: &ItemPlace,
    amount: u32,
    disks: &mut [Disk<Net>],
) -> u32 {
    let Some(resource) = from.resource(host) else {
        return 0;
    };
    let got = from.extract(host, tx, &resource, amount);
    if got == 0 {
        return 0;
    }
    let Some(stack) = resource.to_stack(got) else {
        let _ = from.insert(host, tx, &resource, got);
        return 0;
    };
    let Some(left) = insert(disks, Net::of(host, &stack)) else {
        return got;
    };
    let left_count = left.count();
    if left_count > 0 {
        let _ = from.insert(host, tx, &resource, left_count);
    }
    got - left_count
}

/// Rewrite a wireless grid's menu contents from the network, and remember the
/// promise it makes. Nothing is sent when the view did not change.
fn refresh_menu(
    host: &mut dyn ServerHost,
    uuid: u128,
    window: i32,
    binding: &Binding,
    level: LevelRef,
) {
    let net = network_in(host, level, binding.pos());
    let disks = storages(host, level, &net).disks();
    let held = promises_elsewhere(
        &net,
        binding.dimension(),
        Place::Wireless {
            player: uuid,
            window,
        },
    );
    let entries = if net.online() {
        view_with(
            &disks,
            &held,
            "",
            GRID_SLOTS,
            |stack| host.max_stack_size(stack.stack().item()).unwrap_or(64),
            |key| item_tag_names(host, key),
        )
    } else {
        Vec::new()
    };
    let items = view_items(&entries);
    let unchanged = with_core(
        |core| matches!(core.menus.get(&(uuid, window)), Some(OpenGrid::Wireless { view, .. }) if *view == items),
    );
    if unchanged {
        return;
    }
    let _ = host.menu_set_items(uuid, window, items.clone());
    let promised = promises_of(host, &items);
    let key = ViewKey::new(
        binding.dimension(),
        net.anchor(),
        Place::Wireless {
            player: uuid,
            window,
        },
    );
    with_core(|core| {
        if let Some(OpenGrid::Wireless { view, .. }) = core.menus.get_mut(&(uuid, window)) {
            *view = items;
        }
        core.promises.record(key, promised);
    });
}

/// A wireless grid's menu closed: forget it and release its promise.
pub(crate) fn on_menu_closed(event: &MenuClosedEvent) {
    forget_menu(event.uuid, event.window);
}

/// Forget one grid menu and the promise it made.
fn forget_menu(uuid: u128, window: i32) {
    with_core(|core| {
        if let Some(open) = core.menus.remove(&(uuid, window)) {
            match open {
                OpenGrid::Wireless { .. } => core.promises.release(Place::Wireless {
                    player: uuid,
                    window,
                }),
                OpenGrid::Portable { .. } => {}
                OpenGrid::Crafting { pos, .. } => core.promises.release(Place::CraftingGrid(pos)),
                OpenGrid::Pattern { pos, .. } => core.promises.release(Place::PatternGrid(pos)),
            }
        }
    });
}

/// The server tick: keep every open wireless grid's view current, and forget
/// the menus whose player or window is gone.
pub(crate) fn on_server_tick(host: &mut dyn ServerHost, event: &ServerTickEvent<'_>) {
    if !matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
        return;
    }
    with_core(|core| core.ticks = core.ticks.wrapping_add(1));
    // A carry nobody collected is stale: the break that made it printed no
    // drop, so the next break at that position must not inherit it.
    with_core(|core| {
        if let Some(carried) = &core.carried
            && core.ticks.wrapping_sub(carried.tick) > CARRY_TTL
        {
            core.carried = None;
        }
        if let Some(carried) = &core.portable
            && core.ticks.wrapping_sub(carried.tick) > CARRY_TTL
        {
            core.portable = None;
        }
    });
    let open: Vec<(u128, i32, OpenGrid)> = with_core(|core| {
        core.menus
            .iter()
            .map(|((uuid, window), grid)| (*uuid, *window, grid.clone()))
            .collect()
    });
    for (uuid, window, grid) in open {
        if host.menu(uuid, window).is_none() {
            forget_menu(uuid, window);
            continue;
        }
        match grid {
            OpenGrid::Wireless { binding, .. } => {
                let Some(level) = host.level(binding.dimension()) else {
                    continue;
                };
                refresh_menu(host, uuid, window, &binding, level);
            }
            OpenGrid::Portable { .. } => refresh_portable(host, uuid, window),
            OpenGrid::Crafting { .. } => refresh_crafting(host, uuid, window),
            OpenGrid::Pattern { .. } => refresh_pattern(host, uuid, window),
        }
    }
}

// --- blocks ----------------------------------------------------------------

/// The network kind of the loaded block at `pos`, none when it is not loaded
/// or not a network block.
fn kind_at(host: &dyn Host, pos: [i32; 3]) -> Option<Kind> {
    let level = host.level(host.dimension())?;
    if !level.is_loaded(host, pos) {
        return None;
    }
    let block = level.block(host, pos)?;
    keys().kind_of(block)
}

/// The nodes at `pos` in `level`. A wireless transmitter joins through its
/// `facing` side only; a relay block holds **two** nodes: an input node joining
/// every face but its `facing` (the output face) and an output node joining only
/// that face (upstream's two network-node containers). Every other network block
/// is one node joining all six sides.
fn node_at(host: &dyn Host, level: mod_api::LevelRef, pos: [i32; 3]) -> Vec<Node> {
    if !level.is_loaded(host, pos) {
        return Vec::new();
    }
    let Some(block) = level.block(host, pos) else {
        return Vec::new();
    };
    let Some(kind) = keys().kind_of(block) else {
        return Vec::new();
    };
    // A portable grid is a standalone grid (its own disk), not a network node:
    // upstream gives it no connection strategy at all.
    if kind == Kind::PortableGrid {
        return Vec::new();
    }
    if kind == Kind::WirelessTransmitter {
        return facing_in(host, level, pos)
            .map(|face| vec![Node::facing(kind, face)])
            .unwrap_or_default();
    }
    if kind == Kind::Relay {
        return match facing_in(host, level, pos) {
            Some(face) => vec![Node::all_but(kind, face), Node::facing(kind, face)],
            None => Vec::new(),
        };
    }
    // A detector joins every side but the back of the face its `direction`
    // points at (upstream's `DetectorConnectionStrategy`).
    if kind == Kind::Detector {
        return vec![runtime::detector_node(direction_in(host, level, pos))];
    }
    // A dyed cable joins only its own colour, or the default one, on top of
    // the face rule (upstream's `ColoredConnectionStrategy`).
    if kind == Kind::Cable {
        let color = keys()
            .dyed_cables
            .iter()
            .find(|(key, _)| *key == block)
            .map(|(_, color)| *color);
        return vec![match color {
            Some(color) => Node::plain(kind).colored(color),
            None => Node::plain(kind),
        }];
    }
    vec![Node::plain(kind)]
}

/// The network the block at `start` belongs to in `level`, read from the
/// loaded level (`level_in_place` is false for a parked level, whose blocks
/// can still be read, so the same read answers in another dimension).
fn network_in(host: &dyn Host, level: mod_api::LevelRef, start: [i32; 3]) -> runtime::Network {
    network(start, |pos| node_at(host, level, pos))
}

/// The upgrades a network block holds in its own slots, as the energy model
/// counts them (`Fit`): the transmitter's range and creative range upgrades,
/// a machine's speed and stack upgrades. One reader for both, so the charge
/// and the range can never disagree about what a slot holds.
fn fit_at(host: &dyn Host, level: LevelRef, pos: [i32; 3], slots: usize) -> Fit {
    let Some(entity) = host.block_entity(level, pos) else {
        return Fit::default();
    };
    let keys = keys();
    let mut fit = Fit::default();
    for slot in 0..slots as u32 {
        let Ok(Some(stack)) = entity.item_slot(host, slot) else {
            continue;
        };
        let item = stack.item();
        if item == keys.range_upgrade {
            fit.range += 1;
        }
        if item == keys.creative_range_upgrade {
            fit.creative_range = true;
        }
        if item == keys.speed_upgrade {
            fit.speed += 1;
        }
        if item == keys.stack_upgrade {
            fit.stack += 1;
        }
    }
    fit
}

/// A wireless transmitter's range, read from its four upgrade slots: the base
/// 16 blocks plus 8 per range upgrade, or unlimited with a creative range
/// upgrade (upstream's composite range modifier, which reads the same
/// container the menu edits).
fn range_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> u32 {
    let fit = fit_at(host, level, pos, TRANSMITTER_SLOTS);
    runtime::upgraded_range(fit.range, fit.creative_range)
}

/// How many storage disks a drive holds (upstream charges
/// `DISK_DRIVE_PER_DISK` for each).
fn disks_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> u32 {
    let Some(entity) = host.block_entity(level, pos) else {
        return 0;
    };
    (0..DRIVE_SLOTS as u32)
        .filter(|slot| {
            entity
                .item_slot(host, *slot)
                .ok()
                .flatten()
                .is_some_and(|held| is_disk(&held))
        })
        .count() as u32
}

/// What one controller holds, asked of the game's own `block_energy` handler —
/// the same handler a drain goes through, so the gate and the charge cannot
/// disagree about the buffer. (The handler keeps the amount in the saved
/// compound under `energy`, but reading that compound directly while another
/// node writes through the capability lags the write, and a charged network read
/// as empty.)
fn controller_stored(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> u32 {
    level
        .capability(host, &ENERGY, pos, None)
        .map_or(0, |handler| handler.amount(host))
}

/// The network's buffer: what all its controllers hold together (upstream's
/// `EnergyNetworkComponentImpl.getStored` sums its providers).
fn stored_in(host: &mut dyn ServerHost, level: LevelRef, net: &runtime::Network) -> u32 {
    let mut held = Vec::new();
    for pos in net.of_kind(Kind::Controller) {
        held.push(controller_stored(host, level, pos));
    }
    runtime::bank(held)
}

/// The network's capacity: one controller's buffer for each controller
/// (`CONTROLLER_CAPACITY` × controllers).
fn capacity_in(net: &runtime::Network) -> u32 {
    runtime::CONTROLLER_CAPACITY * net.count(Kind::Controller) as u32
}

/// Take a node's charge from the network's controllers, in order, through the
/// game's energy capability so the write is journaled in the transaction and an
/// FE cable sees the same buffer. Returns how much was taken.
fn draw_from(
    host: &mut dyn ServerHost,
    level: LevelRef,
    net: &runtime::Network,
    amount: u32,
) -> u32 {
    let mut left = amount;
    let mut taken = 0;
    for pos in net.of_kind(Kind::Controller) {
        if left == 0 {
            break;
        }
        let Some(handler) = level.capability(host, &ENERGY, pos, None) else {
            continue;
        };
        let got = host
            .transaction(|host, tx| {
                Ok::<u32, mod_api::PlayerDataRefusal>(handler.extract(host, tx, left))
            })
            .unwrap_or(0);
        taken += got;
        left = left.saturating_sub(got);
    }
    taken
}

/// One node's work gate: upstream's `calculateActive` (`stored >= usage`) and,
/// when it passes, its `doWork` charge. A node that cannot pay does no work and
/// nothing is taken — the network refuses the work, it does not run it on debt.
fn pay(host: &mut dyn ServerHost, level: LevelRef, net: &runtime::Network, usage: u32) -> bool {
    if !runtime::Energy::new(stored_in(host, level, net), usage).energized() {
        return false;
    }
    draw_from(host, level, net, usage) == usage
}

/// A node's charge, as the two places that gate and that read the network's
/// draw both compute it.
fn charge_of(host: &dyn Host, level: LevelRef, kind: Kind, pos: [i32; 3]) -> u32 {
    let fit = match kind {
        Kind::WirelessTransmitter => fit_at(host, level, pos, TRANSMITTER_SLOTS),
        Kind::Importer | Kind::Exporter => fit_at(host, level, pos, MACHINE_SLOTS),
        Kind::StorageBlock => Fit {
            storage_tier: storage_tier_at(host, level, pos).unwrap_or(0),
            ..Fit::default()
        },
        _ => Fit::default(),
    };
    let disks = if kind == Kind::DiskDrive {
        disks_at(host, level, pos)
    } else {
        0
    };
    runtime::usage(kind, fit, disks)
}

/// The network the block at `start` belongs to, in the level in place.
fn network_at(host: &dyn Host, start: [i32; 3]) -> runtime::Network {
    let Some(level) = host.level(host.dimension()) else {
        return runtime::Network::default();
    };
    network_in(host, level, start)
}

// --- the Part: the four network blocks ------------------------------------

/// The Part of the mod's one block-entity type: all four network blocks share
/// it, and it distinguishes them by the block at the position.
struct Network;

#[mod_api::horizon_part]
impl BlockPart for Network {
    /// A directional block faces the block it was placed on (upstream's
    /// `DefaultDirectionType.FACE_CLICKED`: `clickedFace.getOpposite()`), so
    /// the transmitter joins through that side and a machine's source is the
    /// block it was clicked onto.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let block = level.state_block(event.state)?;
        // The detector's own property is `direction`; the other directional
        // blocks carry `facing`. Both get upstream's `FACE_CLICKED` answer,
        // `clickedFace.getOpposite()` (the face pointing at the clicked block).
        if Kind::from_block(block) == Some(Kind::Detector) {
            let face = Face::from_offset(event.context.face.normal())?.opposite();
            return Some(Some(level.block_state_id(&format!(
                "{block}[direction={}]",
                face.property()
            ))?));
        }
        if !matches!(
            Kind::from_block(block),
            Some(
                Kind::WirelessTransmitter
                    | Kind::Importer
                    | Kind::Exporter
                    | Kind::ExternalStorage
                    | Kind::Relay
                    | Kind::PortableGrid,
            )
        ) {
            return None;
        }
        let face = Face::from_offset(event.context.face.normal())?.opposite();
        Some(Some(level.block_state_id(&format!(
            "{block}[facing={}]",
            face.property()
        ))?))
    }

    /// A player removes one of this mod's machines: the completion gate before
    /// anything of the break changes the world (slice 13). `will_harvest` is the
    /// platform's own answer to "will this break hand an item over" — never in
    /// creative, false for a tool the block refuses — so the slots are taken
    /// only when there will be an item to carry them. Every other break leaves
    /// the container untouched, and the engine's ordinary spill is then the
    /// only copy: the port neither clears slots it cannot hand back nor puts a
    /// payload beside a spill.
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let pos = event.pos;
        let kind = kind_at(host, pos)?;
        if kind == Kind::PortableGrid {
            // Its disk and energy are the block's saved data, not a
            // container: take them only when the break hands an item over,
            // exactly the machines' completion gate.
            if runtime::break_plan(event.will_harvest) == runtime::BreakPlan::Carry {
                take_portable(host, pos);
            }
            return None;
        }
        if !kind.carries_contents() {
            return None;
        }
        if runtime::break_plan(event.will_harvest) == runtime::BreakPlan::Carry {
            take_contents(host, pos, kind);
        }
        None
    }

    /// A detector's use opens its menu (slice 39): upstream's `DetectorBlock`
    /// `useItemOn`/`useWithoutItem` reach `DetectorBlockEntity.createMenu`. The
    /// engine opens a mod block's menu only when the mod asks, so the block asks
    /// here (a vanilla container's own use does it for its block).
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        detector_open_menu(host, event.click)
    }

    /// The same menu with an empty hand: upstream's `useWithoutItem` (the
    /// `use_item_on` hook never runs for an empty hand at this pin).
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        detector_open_menu(host, event.click)
    }

    /// Upstream `DetectorBlock.isSignalSource` is true for every detector state
    /// (only its signal depends on `powered`), so redstone dust beside one
    /// connects whether or not it is powered.
    fn is_signal_source(&self, level: &dyn LevelHost, event: &mut mod_api::IsSignalSourceEvent) {
        if kind_of_state(level, event.state) == Some(Kind::Detector) {
            event.source = true;
        }
    }

    /// Upstream `DetectorBlock.getSignal`: 15 while `powered`, 0 otherwise.
    /// `getDirectSignal` is not overridden, so a strong query stays 0.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut mod_api::BlockSignalEvent) {
        if kind_of_state(level, event.state) != Some(Kind::Detector) {
            return;
        }
        let redstone = runtime::detector_redstone(state_flag(level, event.state, "powered"));
        let answer = if event.direct {
            redstone.strong_signal
        } else {
            redstone.weak_signal
        };
        event.signal = answer as i32;
    }

    /// Which blocks answer a comparator: the detector (its signal), and the
    /// drive and the grid (their storage's fullness, recorded by their tick).
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if matches!(
            kind_of_state(level, event.state),
            Some(Kind::Detector | Kind::DiskDrive | Kind::Grid)
        ) {
            event.output = true;
        }
    }

    /// The detector answers upstream `DetectorBlock.getSignal` again, as a
    /// comparator reads it. The drive and the grid answer what their tick
    /// recorded: a block part gets only a `LevelHost`, which cannot open the
    /// block entity, so the storage is read in the tick and looked up here.
    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        match kind_of_state(level, event.state) {
            Some(Kind::Detector) => {
                let powered = state_flag(level, event.state, "powered");
                event.output = runtime::detector_redstone(powered).analog_output as i32;
            }
            Some(Kind::DiskDrive | Kind::Grid) => {
                let dimension = event.dimension.key().id().to_owned();
                let pos = [event.pos.x, event.pos.y, event.pos.z];
                event.output = with_core(|core| {
                    core.comparators
                        .get(&(dimension, pos))
                        .copied()
                        .unwrap_or(0)
                }) as i32;
            }
            _ => {}
        }
    }
}

/// One mod screen slot at `(x, y)` with no empty-slot icon: the geometry a
/// menu slot is drawn at (the pin's `ScreenSlot`).
fn screen_slot(x: f32, y: f32) -> Option<ScreenSlot> {
    Some(ScreenSlot {
        position: [x, y],
        no_item_icon: None,
    })
}

#[mod_api::horizon_part]
impl BlockEntityPart for Network {
    /// Every network block gets a block entity with empty saved data.
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The controller (its `energy_type`), the cable (its connections), the
    /// drive (its disks), the grid (its view), the transmitter (its `active`
    /// state) and the two machines (their work tick) tick.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = matches!(
            Kind::from_block(event.block),
            Some(
                Kind::Controller
                    | Kind::Cable
                    | Kind::DiskDrive
                    | Kind::Grid
                    | Kind::WirelessTransmitter
                    | Kind::Importer
                    | Kind::Exporter
                    | Kind::ExternalStorage
                    | Kind::Interface
                    | Kind::Relay
                    | Kind::StorageBlock
                    | Kind::Detector
                    | Kind::StorageMonitor
                    | Kind::PortableGrid
                    | Kind::CraftingGrid
                    | Kind::PatternGrid
            )
        );
    }

    /// One server tick of a network block (`native_block_entity_tick`).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        match kind_at(host, pos) {
            Some(Kind::Controller) => controller_tick(host, pos, &mut event.entity),
            Some(Kind::Cable) => cable_tick(host, pos),
            Some(Kind::DiskDrive) => drive_tick(host, pos, &mut event.entity),
            Some(Kind::Grid) => grid_tick(host, pos, &mut event.entity),
            Some(Kind::WirelessTransmitter) => transmitter_tick(host, pos),
            Some(kind @ (Kind::Importer | Kind::Exporter)) => {
                machine_tick(host, pos, kind, &mut event.entity);
            }
            Some(Kind::ExternalStorage) => external_storage_tick(host, pos),
            Some(Kind::Interface) => interface_tick(host, pos, &mut event.entity),
            Some(Kind::Relay) => relay_tick(host, pos, &mut event.entity),
            Some(Kind::StorageBlock) => storage_block_tick(host, pos, &mut event.entity),
            Some(Kind::Detector) => detector_tick(host, pos, &mut event.entity),
            Some(Kind::StorageMonitor) => monitor_tick(host, pos, &mut event.entity),
            Some(Kind::PortableGrid) => portable_tick(host, pos, &mut event.entity),
            Some(Kind::CraftingGrid) => crafting_tick(host, pos, &mut event.entity),
            Some(Kind::PatternGrid) => pattern_tick(host, pos, &mut event.entity),
            None => {}
        }
    }

    /// The grid's 9×6 and the drive's 9-slot screen layouts: a mod block's
    /// menu shows on a Horizon client through this layout only.
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        match Kind::from_block(event.block)? {
            Kind::Grid => {
                let slots = (0..GRID_SLOTS)
                    .map(|index| {
                        let (column, row) = (index % 9, index / 9);
                        screen_slot(8.0 + 18.0 * column as f32, 18.0 + 18.0 * row as f32)
                    })
                    .collect();
                Some(Screen {
                    width: 176.0,
                    height: 222.0,
                    slots,
                    inventory_y: 140.0,
                    inventory_x: 8.0,
                    own_labels: false,
                    own_background: false,
                    ..Screen::default()
                })
            }
            Kind::DiskDrive => {
                let slots = (0..DRIVE_SLOTS)
                    .map(|index| screen_slot(8.0 + 18.0 * index as f32, 16.0))
                    .collect();
                Some(Screen {
                    width: 176.0,
                    height: 133.0,
                    slots,
                    inventory_y: 84.0,
                    inventory_x: 8.0,
                    own_labels: false,
                    own_background: false,
                    ..Screen::default()
                })
            }
            Kind::WirelessTransmitter => {
                // Upstream's `WirelessTransmitterScreen`: four upgrade slots in
                // the top row, the player's inventory below.
                let slots = (0..TRANSMITTER_SLOTS)
                    .map(|index| screen_slot(8.0 + 18.0 * index as f32, 16.0))
                    .collect();
                Some(Screen {
                    width: 176.0,
                    height: 133.0,
                    slots,
                    inventory_y: 84.0,
                    inventory_x: 8.0,
                    own_labels: false,
                    own_background: false,
                    ..Screen::default()
                })
            }
            Kind::Importer | Kind::Exporter => {
                // Upstream's `ImporterScreen`/`ExporterScreen`: the nine filter
                // entries in a row, the four upgrade slots under them (upstream
                // puts the upgrades in a right-hand column; the pin's 176-wide
                // panel keeps them on their own row), the inventory below.
                let mut slots: Vec<Option<ScreenSlot>> = (0..FILTER_SLOTS)
                    .map(|index| screen_slot(8.0 + 18.0 * index as f32, 16.0))
                    .collect();
                slots.extend(
                    (0..MACHINE_UPGRADES)
                        .map(|index| screen_slot(8.0 + 18.0 * index as f32, 40.0)),
                );
                Some(Screen {
                    width: 176.0,
                    height: 133.0,
                    slots,
                    inventory_y: 84.0,
                    inventory_x: 8.0,
                    own_labels: false,
                    own_background: false,
                    ..Screen::default()
                })
            }
            Kind::Interface => {
                // Upstream's `InterfaceScreen`: the nine configured resources
                // in the top row, the nine intermediate slots below them.
                let mut slots: Vec<Option<ScreenSlot>> = (0..runtime::INTERFACE_SLOTS)
                    .map(|index| screen_slot(8.0 + 18.0 * index as f32, 16.0))
                    .collect();
                slots.extend(
                    (0..runtime::INTERFACE_SLOTS)
                        .map(|index| screen_slot(8.0 + 18.0 * index as f32, 40.0)),
                );
                Some(Screen {
                    width: 176.0,
                    height: 133.0,
                    slots,
                    inventory_y: 84.0,
                    inventory_x: 8.0,
                    own_labels: false,
                    own_background: false,
                    ..Screen::default()
                })
            }
            Kind::Detector => {
                // Upstream's `DetectorScreen` over `AbstractSingleAmountScreen`:
                // the filter slot, the amount field with its Set button and the
                // six increments, and the player inventory below. A fresh menu
                // starts with an empty, unfocused field.
                with_core(|core| core.detector_field = DetectorField::default());
                Some(Screen {
                    width: runtime::DETECTOR_PANEL[0],
                    height: runtime::DETECTOR_PANEL[1],
                    slots: vec![screen_slot(
                        runtime::DETECTOR_SLOT_AT[0],
                        runtime::DETECTOR_SLOT_AT[1],
                    )],
                    inventory_y: runtime::DETECTOR_INVENTORY[1],
                    inventory_x: runtime::DETECTOR_INVENTORY[0],
                    own_labels: false,
                    own_background: false,
                    ..Screen::default()
                })
            }
            Kind::Controller
            | Kind::Cable
            | Kind::ExternalStorage
            | Kind::Relay
            | Kind::StorageMonitor
            // The portable grid's menu is a native chest menu the mod opens
            // (`open_menu`), so it needs no mod screen layout.
            | Kind::PortableGrid
            // The crafting grid opens its own native chest menu too (slice 27).
            | Kind::CraftingGrid
            // And so does the pattern grid (slice 28).
            | Kind::PatternGrid
            // The artefact's storage-block screen is a nine-slot filter GUI the
            // pin cannot draw; the storage is driven from the network's grid.
            | Kind::StorageBlock => None,
        }
    }

    /// The detector screen's controls (slice 39), drawn over the panel from
    /// the menu's data slots: the mode button, the amount field, its Set button
    /// and the six increments, where upstream's `DetectorScreen` puts its mode
    /// side button and amount screen.
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        if Kind::from_block(event.block) != Some(Kind::Detector) {
            return;
        }
        let [x, y] = event.origin;
        let mode = detector_data_mode(event.data);
        let amount = detector_data_amount(event.data);
        let fuzzy = detector_data_fuzzy(event.data);
        let field = with_core(|core| core.detector_field.clone());
        for (control, rect) in runtime::DETECTOR_CONTROL_RECTS {
            let at = [x + rect[0], y + rect[1]];
            let (label, field_like) = match control {
                DetectorControl::Mode => (format!("Mode: {}", detector_mode_name(mode)), false),
                DetectorControl::Field => (
                    if field.focused {
                        format!("{}_", field.text)
                    } else {
                        amount.to_string()
                    },
                    true,
                ),
                DetectorControl::Set => ("Set".to_owned(), false),
                DetectorControl::Fuzzy => {
                    (format!("F:{}", if fuzzy { "on" } else { "off" }), false)
                }
                DetectorControl::Increment(delta) => (format!("{delta:+}"), false),
            };
            draw_control(event.draw, at, rect[2], rect[3], &label, field_like);
        }
    }

    /// A press on one of the detector screen's controls names its menu button
    /// id; the press then goes no further. The Set button carries the field's
    /// value in the id; a press on the field only focuses it.
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if Kind::from_block(event.block) != Some(Kind::Detector) || event.right {
            return None;
        }
        match detector_control_at(event.at)? {
            DetectorControl::Mode => Some(DETECTOR_MODE_BUTTON),
            DetectorControl::Field => {
                let amount = detector_data_amount(event.data);
                with_core(|core| {
                    core.detector_field.focused = true;
                    core.detector_field.text = amount.to_string();
                });
                Some(DETECTOR_FOCUS_BUTTON)
            }
            DetectorControl::Set => {
                let text = with_core(|core| core.detector_field.text.clone());
                let value = detector_field_value(&text)?.min(DETECTOR_AMOUNT_MAX);
                with_core(|core| core.detector_field = DetectorField::default());
                i32::try_from(value)
                    .ok()
                    .map(|value| DETECTOR_AMOUNT_COMMIT + value)
            }
            DetectorControl::Fuzzy => Some(DETECTOR_FUZZY_BUTTON),
            DetectorControl::Increment(delta) => DETECTOR_AMOUNT_BUTTONS
                .iter()
                .find(|(_, increment)| *increment == delta)
                .map(|(button, _)| *button),
        }
    }

    /// The detector menu's button, on the server: the mode button cycles, the
    /// fuzzy button toggles the filter's fuzzy mode, an increment moves the
    /// amount and a typed amount is committed. The saved compound is the
    /// menu's write target (upstream writes the block entity); the data slots
    /// keep the screen's readout current.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let pos = event.context.pos;
        if kind_at(host, pos) != Some(Kind::Detector) {
            return;
        }
        let press = detector_press(event.context.id);
        let mode = detector_mode_of(&event.entity.nbt);
        let amount = detector_amount_of(&event.entity.nbt);
        let fuzzy = detector_fuzzy_of(&event.entity.nbt);
        let (mode, amount) = apply_detector_press(press, mode, amount);
        let fuzzy = apply_detector_fuzzy(press, fuzzy);
        event.entity.nbt.insert(
            DETECTOR_MODE_KEY.into(),
            Tag::String(detector_mode_name(mode).into()),
        );
        event.entity.nbt.insert(
            DETECTOR_AMOUNT_KEY.into(),
            Tag::Long(i64::try_from(amount).unwrap_or(i64::MAX)),
        );
        event
            .entity
            .nbt
            .insert(DETECTOR_FUZZY_KEY.into(), Tag::Byte(i8::from(fuzzy)));
        let data = detector_menu_data(mode, amount, fuzzy);
        if event.entity.data.len() < DETECTOR_DATA_SLOTS {
            event.entity.data.resize(DETECTOR_DATA_SLOTS, 0);
        }
        event.entity.data[..DETECTOR_DATA_SLOTS].copy_from_slice(&data);
    }

    /// The storage monitor's client renderer (slice 20): draw its configured
    /// resource as a floating item on the block's front face, upstream's
    /// `StorageMonitorBlockEntityRenderer` surface.
    fn block_entity_submit(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut BlockEntitySubmitEvent<'_>,
    ) {
        on_block_entity_submit(host, event);
    }
}

// --- the ticks -------------------------------------------------------------

/// A controller's tick: keep its buffer inside the declared capacity and say
/// which of upstream's four energy levels it is at, in the block's
/// `energy_type` state (`ControllerBlockEntityTicker.updateEnergyTypeInLevel`).
/// The buffer itself is the game's `block_energy` handler's; this only clamps
/// and reads it.
fn controller_tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut ModBlockEntityView<'_>) {
    let capacity = runtime::CONTROLLER_CAPACITY;
    let held = match field(&entity.nbt, ENERGY_KEY) {
        Some(Tag::Int(held)) => u32::try_from(*held).unwrap_or(0),
        _ => 0,
    };
    // Clamp only. A block entity is out of the world during its own tick, so the
    // capability cannot answer for it here and its payload is the only reading;
    // writing the amount back from a snapshot would undo another node's drain
    // from the same tick, so nothing is written unless the buffer is over its
    // capacity (which the handler itself refuses to do).
    let stored = held.min(capacity);
    if stored != held {
        entity.nbt.insert(
            ENERGY_KEY.into(),
            Tag::Int(i32::try_from(stored).unwrap_or(0)),
        );
    }
    // The block's own state is the truth, not a remembered level: a controller
    // replaced at this position (a break and a re-place, another colour) starts
    // at its default `off`, so its level is written whenever the state differs -
    // even when it equals the old block's.
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let current = level.block_property(host, pos, "energy_type");
    if let Some(value) = runtime::energy_property(current.as_deref(), stored, capacity) {
        host.set_block_property(pos, "energy_type", value);
    }
}

/// A cable's six connection bits, from the blocks beside it (upstream's
/// `computeConnections`: a neighbour that accepts the connection - its face
/// rule and, for a dyed cable, its colour - gets its bit). Each bit is written
/// only when the block's state does not already carry it, so a cable replaced
/// at the same position (another dye, a break and a re-place) is corrected on
/// its next tick instead of keeping the old block's properties.
fn cable_tick(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(mine) = node_at(host, level, pos).into_iter().next() else {
        return;
    };
    // The declared state properties, in `neighbours`' order.
    const NAMES: [&str; 6] = ["north", "east", "south", "west", "up", "down"];
    for (index, at) in runtime::neighbours(pos).into_iter().enumerate() {
        let step = [at[0] - pos[0], at[1] - pos[1], at[2] - pos[2]];
        let joins = node_at(host, level, at)
            .into_iter()
            .any(|theirs| runtime::links(mine, theirs, step));
        let name = NAMES[index];
        let value = if joins { "true" } else { "false" };
        if level.block_property(host, pos, name).as_deref() != Some(value) {
            host.set_block_property(pos, name, value);
        }
    }
}

/// A drive's tick: pay its charge (10 FE plus 4 per disk), then mirror its disk
/// items into the cache, or write a change the grid made back into the disk's
/// component. A drive its network cannot pay does no work: the disks are not
/// mirrored, so the grids of that network list nothing (upstream's inactive
/// node). Its saved redstone mode gates the same work first: in HIGH or LOW the
/// drive runs only while its redstone input matches, and a blocked drive pays
/// nothing and mirrors nothing.
fn drive_tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut ModBlockEntityView<'_>) {
    let net = network_at(host, pos);
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    // Upstream's redstone gate: `calculateActive` is false when the mode is not
    // active for the block's input (`RedstoneMode.isActive`), and an inactive
    // node does no work and exposes no storage. A blocked drive mirrors
    // nothing: every grid of the network lists nothing and its comparator
    // reads 0.
    let config = drive_config_from(&entity.nbt);
    if !config
        .redstone
        .is_active(level.has_neighbor_signal(&*host, pos))
    {
        let dimension = host.dimension().to_owned();
        for slot in 0..DRIVE_SLOTS {
            let key = (dimension.clone(), pos, slot);
            // A pending write (a grid deposit the disk has not taken yet) is
            // flushed first: blocking the drive must not lose it.
            let dirty = with_core(|core| core.dirty.remove(&key));
            if dirty {
                let cached = with_core(|core| core.disks.get(&key).cloned());
                if let Some(cached) = cached
                    && let Some(Some(item)) = entity.items.get_mut(slot)
                {
                    write_disk(host, item, &cached);
                }
            }
            with_core(|core| {
                core.disks.remove(&key);
            });
        }
        notify_comparator(host, pos, 0);
        return;
    }
    let cost = charge_of(host, level, Kind::DiskDrive, pos);
    if !pay(host, level, &net, cost) {
        return;
    }
    let dimension = host.dimension().to_owned();
    for slot in 0..DRIVE_SLOTS {
        let key = (dimension.clone(), pos, slot);
        let disk = entity
            .items
            .get(slot)
            .and_then(|held| held.as_ref())
            .filter(|held| is_disk(held))
            .cloned();
        let Some(mut item) = disk else {
            with_core(|core| {
                core.disks.remove(&key);
                core.dirty.remove(&key);
            });
            continue;
        };
        let dirty = with_core(|core| core.dirty.remove(&key));
        if dirty {
            let cached = with_core(|core| core.disks.get(&key).cloned());
            if let Some(cached) = cached {
                write_disk(host, &mut item, &cached);
                if let Some(slot_item) = entity.items.get_mut(slot) {
                    *slot_item = Some(item);
                }
            }
        } else {
            let cached = read_disk(host, &item);
            with_core(|core| core.disks.insert(key, cached));
        }
    }
    // The comparator beside a drive reads how full its disks are, from the
    // cache this tick just updated. The answer changes without the block state
    // changing, so a change is told to the comparators (vanilla's
    // `Level.updateNeighbourForOutputSignal`).
    let disks: Vec<Disk<Net>> = with_core(|core| {
        (0..DRIVE_SLOTS)
            .filter_map(|slot| core.disks.get(&(dimension.clone(), pos, slot)).cloned())
            .collect()
    });
    notify_comparator(host, pos, runtime::fullness_signal(&disks));
}

/// Record a block's comparator answer and, when it changed, tell the
/// comparators beside it to read again: a storage's fullness changes without
/// the block's state changing, so nothing else would update them (the
/// `analog_output` hook's documented `NeighbourUpdate::OutputSignal`).
///
/// The recorded value is what `analog_output` answers, so a comparator placed
/// between two ticks reads the last tick's storage, never a stale promise. An
/// unloaded level or an invalid state is no reason to fail a tick: the next
/// one retries.
fn notify_comparator(host: &mut dyn ServerHost, pos: [i32; 3], signal: u32) {
    let dimension = host.dimension().to_owned();
    let changed = with_core(|core| {
        let old = core.comparators.insert((dimension, pos), signal);
        // An absent entry reads as 0, exactly what a comparator saw before.
        old.unwrap_or(0) != signal
    });
    if !changed {
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(state) = level.block_state(host, pos) else {
        return;
    };
    let _ = level.update_neighbors(host, pos, state, mod_api::NeighbourUpdate::OutputSignal);
}

/// The view slots a grid last put in its menu, and which of them hold a stack
/// the network refused (the player's own until they empty it).
struct ViewState {
    slots: Vec<Option<Net>>,
    owned: Vec<bool>,
    initialised: bool,
}

/// One saved field by its key. A compound is keyed by Java's lossless UTF-16
/// strings, whose type the API does not export (and a second SDK path dependency
/// is what the launcher refuses), so the lookup spells the key the way Java does
/// and compares the stored units. The same shape as the API's own `Tag::get`.
fn field<'a>(data: &'a Compound, name: &str) -> Option<&'a Tag> {
    let units: Vec<u16> = name.encode_utf16().collect();
    data.iter()
        .find(|(key, _)| key.0 == units)
        .map(|(_, tag)| tag)
}

fn view_state(host: &dyn Host, entity: &ModBlockEntityFields) -> ViewState {
    let mut state = ViewState {
        slots: vec![None; GRID_SLOTS],
        owned: vec![false; GRID_SLOTS],
        initialised: false,
    };
    let Some(Tag::List(marks)) = field(&entity.nbt, VIEW_KEY) else {
        return state;
    };
    state.initialised = true;
    for (index, mark) in marks.iter().enumerate().take(GRID_SLOTS) {
        let Tag::Compound(mark) = mark else {
            continue;
        };
        state.owned[index] = matches!(field(mark, "owned"), Some(Tag::Byte(1)));
        let Some(Tag::Compound(item)) = field(mark, "item") else {
            continue;
        };
        state.slots[index] = ItemStack::from_nbt(host, item)
            .filter(|stack| stack.count() > 0)
            .map(|stack| Net::of(host, &stack));
    }
    state
}

fn save_view(
    host: &dyn Host,
    entity: &mut ModBlockEntityFields,
    slots: &[Option<Net>],
    owned: &[bool],
) {
    let marks: Vec<Tag> = (0..GRID_SLOTS)
        .map(|index| {
            let mut mark = Compound::new();
            if owned.get(index).copied().unwrap_or(false) {
                mark.insert("owned".into(), Tag::Byte(1));
            }
            if let Some(item) = slots
                .get(index)
                .and_then(|slot| slot.as_ref())
                .and_then(|stack| stack.stack().to_nbt(host))
            {
                mark.insert("item".into(), Tag::Compound(item));
            }
            Tag::Compound(mark)
        })
        .collect();
    entity.nbt.insert(VIEW_KEY.into(), Tag::List(marks));
}

/// A grid's tick: reconcile what the player did to the menu's slots with the
/// network, then show the network's resources again.
fn grid_tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut ModBlockEntityView<'_>) {
    let dimension = host.dimension().to_owned();
    let net = network_at(host, pos);
    let online = net.online();
    let level = host.level(host.dimension());
    // Upstream's redstone gate first: `calculateActive` is false when the saved
    // mode is not active for the block's input, and an inactive grid lists
    // nothing, refuses deposits and answers its comparator 0 (`RedstoneMode`).
    let redstone = grid_config_from(&entity.nbt).redstone;
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    let redstone_active = redstone.is_active(powered);
    // The node works only when the network can pay its grid charge: a grid on a
    // 0-FE network is inactive and lists nothing, while the disks keep what they
    // hold (upstream's `calculateActive` + `doWork`).
    let mut works = false;
    if online
        && redstone_active
        && let Some(level) = level
    {
        works = pay(
            host,
            level,
            &net,
            runtime::usage(Kind::Grid, Fit::default(), 0),
        );
    }
    let drives: Vec<[i32; 3]> = net.of_kind(Kind::DiskDrive).collect();
    let keys: Vec<DiskKey> = drive_keys(&dimension, &drives);
    // Each drive's saved configuration, read once: the menu's deposits and
    // withdrawals honour the same access mode, void excess, priority and
    // filter the network's live path does (upstream applies the drive's
    // `StorageConfigurationContainer` to its one storage node).
    let mut drive_configs: Vec<runtime::DriveConfig> = Vec::with_capacity(drives.len());
    for drive in &drives {
        drive_configs.push(match level {
            Some(level) => drive_config_at(&*host, level, *drive),
            None => runtime::DriveConfig::default(),
        });
    }
    // Only the slots the drives already mirror, in the same order, so a
    // change written back lands in the disk it came from. The cache keeps the
    // raw disk; the configuration is applied to the copies the menu works on.
    let (used, raw_disks): (Vec<DiskKey>, Vec<Disk<Net>>) = with_core(|core| {
        keys.iter()
            .filter(|key| core.disks.contains_key(*key))
            .map(|key| (key.clone(), core.disks[key].clone()))
            .unzip()
    });
    let drive_disks: Vec<Disk<Net>> = used
        .iter()
        .zip(raw_disks)
        .map(|(key, disk)| {
            let config = drives
                .iter()
                .position(|drive| *drive == key.1)
                .map(|index| drive_configs[index].clone())
                .unwrap_or_default();
            config.apply(disk)
        })
        .collect();
    // Relay pass-throughs come first (the input networks' storage), then this
    // network's own external storages, then its drives' tick cache. External
    // storages lead the local disks so a free disk slot cannot shadow the
    // inventory a block exposes (the port has no insertion-priority surface).
    let relays = level.map_or_else(Vec::new, |level| live_relay(host, level, &net));
    let relay_disks: Vec<Disk<Net>> = relays
        .iter()
        .flat_map(|r| {
            network_disks(&r.live, &r.external)
                .into_iter()
                .chain(r.blocks.iter().map(|block| block.disk.clone()))
        })
        .collect();
    let relay_count = relay_disks.len();
    let external = level.map_or_else(Vec::new, |level| live_external(host, level, &net));
    let external_count = external.len();
    // Storage blocks come last: their own storage is read from the cache the
    // block's tick flushes into its saved payload, like a drive's disks.
    let blocks = level.map_or_else(Vec::new, |level| live_blocks(host, level, &net, &dimension));
    let block_count = blocks.len();
    let mut disks: Vec<Disk<Net>> = relay_disks
        .into_iter()
        .chain(external.iter().map(|storage| storage.disk.clone()))
        .chain(drive_disks)
        .chain(blocks.iter().map(|block| block.disk.clone()))
        .collect();
    stamp(host, &mut disks);

    let mut state = view_state(host, entity);
    let after: Vec<Option<Net>> = (0..GRID_SLOTS)
        .map(|index| {
            entity
                .items
                .get(index)
                .and_then(|slot| slot.as_ref())
                .filter(|stack| stack.count() > 0)
                .map(|stack| Net::of(host, stack))
        })
        .collect();
    // What the slots hold once this tick's deltas are applied. A refused
    // deposit leaves only its *remainder* there: the slot must be rebuilt from
    // this, never from `after`, or the player keeps the refused items too.
    let mut current = after.clone();
    if state.initialised {
        for delta in runtime::deltas(&state.slots, &after, &state.owned) {
            match delta {
                Delta::Withdraw { slot, stack } => {
                    // The player took it out of the menu already; take it off
                    // the network. `view_with` promised this grid at most what
                    // the network held, so no other grid can have taken it.
                    extract(&mut disks, &stack.key(), stack.count());
                    current[slot] = None;
                }
                Delta::Deposit { slot, stack } => {
                    // `None` means the network took every item; only a real
                    // remainder stays in the slot as the player's own. (The
                    // answer is an `Option`, not a zero-count stack: a stack
                    // cannot hold zero items, and a clamped one reads as a
                    // refused deposit — the 1-item ghost this fix removes.)
                    let left = if works {
                        insert(&mut disks, stack)
                    } else {
                        Some(stack)
                    };
                    match left {
                        Some(left) => {
                            state.owned[slot] = true;
                            if let Some(slot_item) = entity.items.get_mut(slot) {
                                *slot_item = Some(left.stack().clone());
                            }
                            current[slot] = Some(left);
                        }
                        None => current[slot] = None,
                    }
                }
            }
        }
    }
    // Any slot the player emptied stops being theirs.
    for (index, flag) in state.owned.iter_mut().enumerate() {
        if *flag && after[index].is_none() {
            *flag = false;
        }
    }

    // Write the network's changes back into the drives' caches. Only a disk the
    // view actually changed is marked dirty: marking every disk on every tick
    // made the drive rewrite each disk item each tick, and a change made to a
    // disk's component from outside (a `/data merge`, another tool) was replaced
    // by the stale cache one tick later.
    with_core(|core| {
        for (key, disk) in used
            .iter()
            .zip(disks[relay_count + external_count..].iter())
        {
            // The cache holds the raw disk; only the contents are compared and
            // stored back, so a drive's configuration never marks it dirty.
            let changed = match core.disks.get(key) {
                Some(cached) => {
                    cached.entries() != disk.entries() || cached.times() != disk.times()
                }
                None => false,
            };
            if changed && let Some(mut raw) = core.disks.get(key).cloned() {
                raw.set_entries(disk.entries().to_vec());
                raw.set_times(disk.times().to_vec());
                core.disks.insert(key.clone(), raw);
                core.dirty.insert(key.clone());
            }
        }
    });
    // A relay's input storage and the external storages' changes go back to the
    // containers they face in their own transaction; the drive caches above are
    // in-memory only. The relay segments are in `disks()` order.
    if relay_count + external_count > 0
        && let Some(level) = level
    {
        let _ = host.transaction(|host, tx| {
            let mut at = 0;
            for relay in &relays {
                let len = relay.external.len() + relay.live.len() + relay.blocks.len();
                let segment = &disks[at..at + len];
                write_back_external_in(
                    host,
                    tx,
                    level,
                    &relay.external,
                    &segment[..relay.external.len()],
                );
                write_back_in(
                    host,
                    tx,
                    level,
                    &relay.live,
                    &segment[relay.external.len()..relay.external.len() + relay.live.len()],
                );
                write_back_blocks(
                    &relay.blocks,
                    &segment[relay.external.len() + relay.live.len()..],
                    &dimension,
                );
                at += len;
            }
            write_back_external_in(
                host,
                tx,
                level,
                &external,
                &disks[relay_count..relay_count + external_count],
            );
            Ok::<(), mod_api::BlockEntityItemError>(())
        });
    }
    if block_count > 0 {
        let from = relay_count + external_count + used.len();
        write_back_blocks(&blocks, &disks[from..from + block_count], &dimension);
    }
    // The comparator beside a grid reads its view's fullness: the same summed
    // storages the view is built from, after the player's deposits and
    // withdrawals - and 0 while the redstone mode keeps the grid inactive (its
    // view lists nothing). A change is told to the comparators (no state
    // changes).
    let signal = if redstone_active {
        runtime::fullness_signal(&disks)
    } else {
        0
    };
    notify_comparator(host, pos, signal);

    // Rebuild the view: the player's own stacks stay, the rest shows what the
    // network still has once every *other* grid's promise is set aside, in the
    // grid's sort order.
    let filter = with_core(|core| {
        core.filters
            .get(&(dimension.clone(), pos))
            .cloned()
            .unwrap_or_default()
    });
    // The grid's sort order (upstream's sorting side buttons; the command
    // stands in for them). The default is quantity ascending.
    let sort = with_core(|core| {
        core.sorts
            .get(&(dimension.clone(), pos))
            .copied()
            .unwrap_or_default()
    });
    // The grid's page (upstream's scrollbar; the command stands in for it).
    let page = with_core(|core| {
        core.pages
            .get(&(dimension.clone(), pos))
            .copied()
            .unwrap_or_default()
    });
    // The grid's view type and autocraftable filter (upstream's side buttons;
    // the command stands in for them).
    let grid_view = with_core(|core| {
        core.views
            .get(&(dimension.clone(), pos))
            .copied()
            .unwrap_or_default()
    });
    let held = with_core(|core| {
        let key = ViewKey::new(&dimension, net.anchor(), Place::Grid(pos));
        // Forget the promises of grids that are no longer there: a broken grid
        // must not keep hiding the network's stock from the others. The block
        // is the truth, not the cache (a replaced block can leave its entity
        // behind for a tick). A wireless grid's menu is forgotten by its own
        // close, and by the tick when its window is gone.
        core.promises.retain(|key| {
            key.dimension != dimension
                || match key.place {
                    Place::Grid(grid) => grid == pos || kind_at(host, grid) == Some(Kind::Grid),
                    Place::CraftingGrid(grid) => kind_at(host, grid) == Some(Kind::CraftingGrid),
                    Place::PatternGrid(grid) => kind_at(host, grid) == Some(Kind::PatternGrid),
                    Place::Wireless { .. } => true,
                }
        });
        core.promises.promised_elsewhere(&key)
    });
    let paged = if works {
        runtime::view_paged_with(
            &disks,
            &held,
            &filter,
            sort,
            grid_view,
            page,
            GRID_SLOTS,
            |stack| host.max_stack_size(stack.stack().item()).unwrap_or(64),
            |key| item_tag_names(host, key),
        )
    } else {
        runtime::PagedView {
            entries: Vec::new(),
            total: 0,
        }
    };
    // The whole view's size, so the page command prints and checks the count.
    with_core(|core| {
        core.page_totals
            .insert((dimension.clone(), pos), paged.total)
    });
    let mut slots: Vec<Option<ItemStack>> = vec![None; GRID_SLOTS];
    let mut owned = vec![false; GRID_SLOTS];
    let mut entries = paged.entries.into_iter();
    for index in 0..GRID_SLOTS {
        if state.owned[index]
            && let Some(keep) = current[index].clone()
        {
            slots[index] = Some(keep.owned());
            owned[index] = true;
            continue;
        }
        slots[index] = entries.next().map(Net::owned);
    }
    // Promise the next grid only what this one does not show.
    let promised = slots
        .iter()
        .flatten()
        .map(|stack| (resource_key(host, stack), stack.count()))
        .collect::<Vec<_>>();
    with_core(|core| {
        core.promises.record(
            ViewKey::new(&dimension, net.anchor(), Place::Grid(pos)),
            promised,
        );
    });
    entity.items = slots;
    let rebuilt: Vec<Option<Net>> = entity
        .items
        .iter()
        .map(|slot| slot.as_ref().map(|stack| Net::of(host, stack)))
        .collect();
    save_view(host, entity, &rebuilt, &owned);

    // The block state says whether the grid works: an offline or unpowered grid
    // is dark.
    let previous = with_core(|core| core.active.get(&(dimension.clone(), pos)).copied());
    if previous != Some(works) {
        host.set_block_property(pos, "active", if works { "true" } else { "false" });
        with_core(|core| core.active.insert((dimension, pos), works));
    }
}

/// An external storage's tick (slice 14): pay its 6 FE/tick while its network
/// is online, as upstream's `doWork` does. The faced inventory itself is read
/// live by whichever grid or machine is using the network.
fn external_storage_tick(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let net = network_at(host, pos);
    if net.online()
        && let Some(level) = host.level(host.dimension())
    {
        pay(
            host,
            level,
            &net,
            runtime::usage(Kind::ExternalStorage, Fit::default(), 0),
        );
    }
}

/// Which finite storage-block tier the block at `pos` is (0 = 1k … 3 = 64k).
/// The four tiers share one `Kind`, so the charge and the info readout recover
/// the tier from the block id rather than from the network census.
fn storage_tier_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<usize> {
    let block = level.block(host, pos)?;
    keys().storage_blocks.iter().position(|key| *key == block)
}

/// A storage block's tick (slice 17): upstream's `StorageBlock` ticker runs
/// `updateActiveness` and `doWork` on the block's storage node, which pays its
/// tier's FE per tick. The 2.0.9 blockstate declares no `active` property, so
/// there is no state to write; the storage itself is read live by whichever
/// grid or machine uses the network (the port's stand-in for upstream's
/// world-level storage repository is the block entity's saved data).
fn storage_block_tick(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    entity: &mut ModBlockEntityView<'_>,
) {
    let dimension = host.dimension().to_owned();
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let Some(tier) = storage_tier_at(&*host, level, pos) else {
        return;
    };
    // Flush the cache the grids and machines wrote into this block's saved
    // payload. The engine rebuilds a mod block entity's payload from the tick's
    // compound, so this is the only write that survives the next tick.
    let pending = with_core(|core| core.blocks.get(&(dimension.clone(), pos)).cloned());
    if let Some(disk) = pending {
        let data = storage_block_data(&*host, &disk);
        for key in [STORAGE_BLOCK_KEY, STORAGE_BLOCK_TIMES_KEY] {
            if let Some(value) = field(&data, key) {
                entity.nbt.insert(key.into(), value.clone());
            }
        }
    }
    // Upstream's redstone gate (`calculateActive`): a block in the wrong mode
    // for its input does no work and pays nothing. The pending write above is
    // flushed first, so a deposit made before the mode changed is not lost.
    let redstone = storage_block_config_of(&entity.nbt).redstone;
    if !redstone.is_active(level.has_neighbor_signal(&*host, pos)) {
        return;
    }
    let net = network_at(host, pos);
    if net.online() {
        let fit = Fit {
            storage_tier: tier,
            ..Fit::default()
        };
        pay(
            host,
            level,
            &net,
            runtime::usage(Kind::StorageBlock, fit, 0),
        );
    }
}

/// A detector's tick (slice 19). Upstream's `DetectorNetworkNode.isActivated`
/// compares the network's amount of the configured resource with the set amount
/// under UNDER/EQUAL/ABOVE, and `DetectorBlockEntity.updateActiveness` writes the
/// block's `POWERED` state property (15 when set, 0 otherwise). The port mirrors
/// that boolean block state directly, so a `ctl block` read is the parsed signal.
/// The configured resource / amount / mode live in the block entity's saved
/// compound (the shape the detector's menu would write, seeded here by the
/// harness with `data merge block`).
fn detector_tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut ModBlockEntityView<'_>) {
    let dimension = host.dimension().to_owned();
    let Some(level) = host.level(&dimension) else {
        return;
    };
    // The filter slot is the menu's resource (slice 39); the saved field is
    // the pre-menu shape, kept for seeds and old worlds.
    let slot = entity
        .items
        .first()
        .and_then(|slot| slot.as_ref())
        .map(|stack| resource_key(&*host, stack));
    let resource = slot.or_else(|| match field(&entity.nbt, DETECTOR_RESOURCE_KEY) {
        Some(Tag::String(id)) => Some(id.to_string_lossy()),
        _ => None,
    });
    let threshold = detector_amount_of(&entity.nbt);
    let mode = detector_mode_of(&entity.nbt);
    let fuzzy = detector_fuzzy_of(&entity.nbt);
    let net = network_at(host, pos);
    let disks = storages(host, level, &net).disks();
    // A network entry's key is `id#damage#components` (`resource_key`); fuzzy
    // mode compares the item id only and exact mode the whole key, upstream's
    // two amount strategies (`FuzzyDetectorAmountStrategy` vs
    // `DetectorAmountStrategyImpl`).
    let in_network: u64 = match resource.as_deref() {
        Some(key) => detector_amount(
            disks
                .iter()
                .flat_map(|disk| disk.entries().iter())
                .map(|entry| (entry.key.as_str(), u64::from(entry.count()))),
            key,
            fuzzy,
        ),
        None => 0,
    };
    // The readout names the resource by its item id, as the pre-slice line did:
    // the exact/fuzzy difference is the network count and the fuzzy word, not a
    // key spelling in the chat.
    let resource_name = resource
        .as_deref()
        .map(|key| key.split('#').next().unwrap_or(key))
        .unwrap_or("none")
        .to_owned();
    let online = net.online();
    // Upstream's `isActivated` also needs the node active (its network can pay
    // the charge). Compute the readout before the gate so `/refinedstorage info`
    // always reports the network's real amount, then gate the signal.
    let paid = online && pay(host, level, &net, runtime::DETECTOR_USAGE);
    let activated = paid && resource.is_some() && detector_activated(mode, in_network, threshold);
    let powered = detector_signal(activated) > 0;
    let key = (dimension, pos);
    let previous = with_core(|core| core.detector_powered.get(&key).copied());
    if previous != Some(powered) {
        host.set_block_property(pos, "powered", if powered { "true" } else { "false" });
        with_core(|core| core.detector_powered.insert(key.clone(), powered));
    }
    // The menu's data slots: the mode and the amount in two 16-bit halves,
    // for the detector screen (one write when they changed).
    let data = detector_menu_data(mode, threshold, fuzzy);
    if entity.data.len() < DETECTOR_DATA_SLOTS {
        entity.data.resize(DETECTOR_DATA_SLOTS, 0);
    }
    if entity.data[..DETECTOR_DATA_SLOTS] != data {
        entity.data[..DETECTOR_DATA_SLOTS].copy_from_slice(&data);
    }
    with_core(|core| {
        core.detector_state.insert(
            key,
            DetectorState {
                resource: resource_name,
                threshold,
                mode,
                fuzzy,
                in_network,
                powered,
            },
        );
    });
}

/// The detector's saved threshold (`DetectorAmount`, an int or a long; a
/// negative value counts as 0).
fn detector_amount_of(nbt: &Compound) -> u64 {
    match field(nbt, DETECTOR_AMOUNT_KEY) {
        Some(Tag::Int(n)) => (*n).max(0) as u64,
        Some(Tag::Long(n)) => (*n).max(0) as u64,
        _ => 0,
    }
}

/// The detector's saved mode (`DetectorMode`), upstream's default EQUAL when
/// absent or unrecognised.
fn detector_mode_of(nbt: &Compound) -> DetectorMode {
    match field(nbt, DETECTOR_MODE_KEY) {
        Some(Tag::String(name)) => detector_mode(&name.to_string_lossy()),
        _ => DetectorMode::Equal,
    }
}

/// The detector filter's saved fuzzy flag (`fm`), off when absent - upstream's
/// `FilterWithFuzzyMode` default.
fn detector_fuzzy_of(nbt: &Compound) -> bool {
    matches!(field(nbt, DETECTOR_FUZZY_KEY), Some(Tag::Byte(1)))
}

/// A click on a detector opens its menu (`DetectorBlockEntity.createMenu`), as
/// the tank's use does for its own; Some(Success) only when the menu opened.
fn detector_open_menu(
    host: &mut dyn ServerHost,
    click: &mod_api::BlockClick<'_>,
) -> Option<InteractionResult> {
    if kind_at(host, click.pos) != Some(Kind::Detector) {
        return None;
    }
    let level = host.level(click.dimension.key().id())?;
    let player = host.player(click.player)?;
    let entity = host.block_entity(level, click.pos)?;
    matches!(player.open_menu(host, entity), Ok(true)).then_some(InteractionResult::Success)
}

/// One drawn control of a mod screen: a filled box with its label, in GUI
/// pixels. A field-like control is drawn dark, as vanilla's text field.
fn draw_control(
    draw: &mut dyn DrawContext,
    at: [f32; 2],
    width: f32,
    height: f32,
    label: &str,
    field_like: bool,
) {
    draw.fill(
        [at[0], at[1], width, height],
        if field_like { 0xFF30_3030 } else { 0xFF6E_6E6E },
    );
    draw.fill([at[0], at[1], width, 1.0], 0xFF2B_2B2B);
    draw.text(label, [at[0] + 2.0, at[1] + 4.0], 0xFFFF_FFFF, false);
}

/// A typed character on the detector's screen: the amount field takes digits
/// while it has the focus. The field is the mod's own - a container screen has
/// no text box of the mod's - so the characters arrive through the hook.
pub(crate) fn on_screen_char(
    _host: &dyn ClientHost,
    event: &mut ScreenCharTypedPreEvent<'_>,
) -> Flow {
    if !on_detector_screen(event.screen) || !with_core(|core| core.detector_field.focused) {
        return Flow::Continue;
    }
    if with_core(|core| detector_field_type(&mut core.detector_field.text, event.c)) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

/// A key on the detector's screen: backspace edits the focused amount field,
/// Enter or Escape leaves it.
pub(crate) fn on_screen_key(
    _host: &dyn ClientHost,
    event: &mut ScreenKeyPressedPreEvent<'_>,
) -> Flow {
    if !on_detector_screen(event.screen) || !with_core(|core| core.detector_field.focused) {
        return Flow::Continue;
    }
    match event.key {
        "key.keyboard.backspace" => {
            with_core(|core| detector_field_backspace(&mut core.detector_field.text));
            Flow::Cancel
        }
        "key.keyboard.enter" | "key.keyboard.keypad.enter" | "key.keyboard.escape" => {
            with_core(|core| core.detector_field.focused = false);
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

/// Whether `screen` is a detector's menu: the mod menu type every detector
/// opens.
fn on_detector_screen(screen: &mod_api::ScreenView<'_>) -> bool {
    screen.menu == Some(DETECTOR_MENU)
}

/// A storage monitor's tick (slice 20). Upstream's `StorageMonitorBlockEntity`
/// displays `rootStorage.get(configuredResource)` on its front face; the port
/// caches that parsed amount and its active flag so `/refinedstorage info` and
/// the `block_entity_submit` renderer read the same numbers. It is an always-on
/// network node charged 4 FE/tick (`DefaultEnergyUsage.STORAGE_MONITOR`) and
/// mirrors its activeness in the block's `active` state.
fn monitor_tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut ModBlockEntityView<'_>) {
    let dimension = host.dimension().to_owned();
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let resource = match field(&entity.nbt, MONITOR_RESOURCE_KEY) {
        Some(Tag::String(id)) => Some(id.to_string_lossy()),
        _ => None,
    };
    let net = network_at(host, pos);
    let disks = storages(host, level, &net).disks();
    let entries: Vec<(String, u32)> = disks
        .iter()
        .flat_map(|disk| disk.entries().iter())
        .map(|entry| (entry.key(), entry.count()))
        .collect();
    let amount = monitor_amount(
        entries.iter().map(|(key, count)| (key.as_str(), *count)),
        resource.as_deref(),
    );
    let active = net.online() && pay(host, level, &net, runtime::STORAGE_MONITOR_USAGE);
    let key = (dimension.clone(), pos);
    let previous = with_core(|core| core.active.get(&key).copied());
    if previous != Some(active) {
        host.set_block_property(pos, "active", if active { "true" } else { "false" });
        with_core(|core| core.active.insert(key.clone(), active));
    }
    with_core(|core| {
        core.monitor_state.insert(
            key,
            MonitorState {
                resource: resource.unwrap_or_else(|| "none".to_owned()),
                amount,
                active,
                usage: runtime::STORAGE_MONITOR_USAGE,
            },
        );
    });
}

/// A relay's tick (slice 16). Upstream's `RelayBlockEntity` holds two network
/// nodes: the input node belongs to the network on every face but `facing` and
/// the output node to the network through `facing`. Each charges 8 FE/tick;
/// `RelayOutputNetworkNode.getEnergyUsage` only charges while a component is
/// delegated, which here means the storage pass-through is enabled. The block's
/// `active` state mirrors the input node's activeness (`activenessChanged`).
fn relay_tick(host: &mut dyn ServerHost, pos: [i32; 3], _entity: &mut ModBlockEntityView<'_>) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(face) = facing_in(host, level, pos) else {
        return;
    };
    let passing = relay_storage_on(host, level, pos);
    let input = relay_input_network(host, level, pos, face).unwrap_or_default();
    let output = network_in(host, level, neighbour(pos, face));
    // The input half runs while its own network has a controller and can pay;
    // the output half pays its 8 from the network on the facing side, but only
    // while something is actually passed through.
    let mut active = false;
    if input.online() && pay(host, level, &input, runtime::RELAY_INPUT_USAGE) {
        active = true;
    }
    let output_charge = runtime::relay_output_usage(passing && active);
    if output_charge > 0 && output.online() {
        let _ = pay(host, level, &output, output_charge);
    }
    let key = (host.dimension().to_owned(), pos);
    let previous = with_core(|core| core.active.get(&key).copied());
    if previous != Some(active) {
        host.set_block_property(pos, "active", if active { "true" } else { "false" });
        with_core(|core| core.active.insert(key, active));
    }
}

/// An interface's tick (slice 15): pay its 4 FE/tick while the network is
/// online, set `active` from that gate, then run one work pass per slot.
///
/// Upstream's `InterfaceNetworkNode.doWork` fills the nine intermediate slots
/// from the network with what the filter names (up to the 64-item item export
/// limit), returns what the filter no longer names, and inserts what an
/// external block put into an unconfigured slot — all instantly, with no
/// upgrade interval. The buffer itself is the `ITEMS` container a hopper sees,
/// read here from the block entity's own nine buffer slots.
fn interface_tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut ModBlockEntityView<'_>) {
    let net = network_at(host, pos);
    let mut active = false;
    if net.online()
        && let Some(level) = host.level(host.dimension())
    {
        active = pay(
            host,
            level,
            &net,
            runtime::usage(Kind::Interface, Fit::default(), 0),
        );
    }
    let key = (host.dimension().to_owned(), pos);
    let previous = with_core(|core| core.active.get(&key).copied());
    if previous != Some(active) {
        host.set_block_property(pos, "active", if active { "true" } else { "false" });
        with_core(|core| core.active.insert(key, active));
    }
    if !active {
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };

    // The network's storages, without this block's own buffer: extracting from
    // the buffer would just move items from a slot back into itself.
    let storages = storages(host, level, &net);
    let mut disks = storages.disks();
    stamp(host, &mut disks);

    let wanted: Vec<Option<String>> = (0..runtime::INTERFACE_SLOTS)
        .map(|slot| {
            entity.items[slot]
                .as_ref()
                .map(|stack| resource_key(host, stack))
        })
        .collect();
    for (slot, want) in wanted.iter().enumerate() {
        let buffer = INTERFACE_FILTER_SLOTS + slot;
        let exported = entity.items[buffer]
            .as_ref()
            .map(|stack| (resource_key(host, stack), stack.count()));
        let available = want
            .as_deref()
            .map_or(0, |key| runtime::amount(&disks, key) as u32);
        let plan = runtime::interface_plan(
            want.as_deref(),
            exported.as_ref().map(|(key, count)| (key.as_str(), *count)),
            available,
            runtime::INTERFACE_EXPORT_LIMIT,
        );
        match plan {
            runtime::InterfaceStep::Nothing => {}
            runtime::InterfaceStep::Extract { key, amount } => {
                let Some(got) = runtime::extract(&mut disks, &key, amount) else {
                    continue;
                };
                let taken = got.count();
                entity.items[buffer] = Some(match exported {
                    Some((_, held)) => {
                        let mut stack = got.owned();
                        let _ = stack.set_count(held + taken);
                        stack
                    }
                    None => got.owned(),
                });
            }
            runtime::InterfaceStep::Return { key: _, amount: _ } => {
                let Some(stack) = entity.items[buffer].clone() else {
                    continue;
                };
                let put = Net::of(host, &stack);
                entity.items[buffer] = runtime::insert(&mut disks, put).map(Net::owned);
            }
        }
    }

    let _ = host.transaction(|host, tx| {
        let dimension = host.dimension().to_owned();
        storages.write_back(host, tx, level, &dimension, &disks);
        Ok::<(), mod_api::PlayerDataRefusal>(())
    });
}

/// A transmitter's tick: `active` is whether the network it joins has a
/// controller **and can pay the transmitter's charge** (16 FE a tick plus 8 per
/// range upgrade). It joins through its facing side only, so a transmitter
/// placed with its face away from a cable is offline and answers no use; one
/// whose network cannot pay is inactive and answers no use either (upstream's
/// `stored >= getEnergyUsage()`).
fn transmitter_tick(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let net = network_at(host, pos);
    let mut active = false;
    if net.online()
        && let Some(level) = host.level(host.dimension())
    {
        let cost = charge_of(host, level, Kind::WirelessTransmitter, pos);
        active = pay(host, level, &net, cost);
    }
    let key = (host.dimension().to_owned(), pos);
    let previous = with_core(|core| core.active.get(&key).copied());
    if previous == Some(active) {
        return;
    }
    host.set_block_property(pos, "active", if active { "true" } else { "false" });
    with_core(|core| core.active.insert(key, active));
}

// --- the two transfer machines (slice 7) -----------------------------------

/// The working face of a machine: its `facing` state (upstream's `direction`),
/// the side whose neighbour it reads or writes.
fn facing_at(host: &dyn Host, pos: [i32; 3]) -> Option<Face> {
    let level = host.level(host.dimension())?;
    level
        .block_property(host, pos, "facing")
        .as_deref()
        .and_then(Face::from_property)
}

/// The block one step out of `pos` through `face`.
fn neighbour(pos: [i32; 3], face: Face) -> [i32; 3] {
    let step = face.offset();
    [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]]
}

/// The pin's direction for one of the port's faces (the side a machine asks a
/// neighbour's capability through).
fn direction(face: Face) -> mod_api::Direction {
    match face {
        Face::North => mod_api::Direction::North,
        Face::East => mod_api::Direction::East,
        Face::South => mod_api::Direction::South,
        Face::West => mod_api::Direction::West,
        Face::Up => mod_api::Direction::Up,
        Face::Down => mod_api::Direction::Down,
    }
}

/// What a machine's own slots hold: how many speed and stack upgrades, and the
/// resource keys its filter entries name (an empty list is upstream's empty
/// `BLOCK` filter, which blocks nothing).
fn machine_slots(host: &dyn Host, items: &[Option<ItemStack>]) -> (u32, u32, Vec<String>) {
    let keys = keys();
    let mut speed = 0;
    let mut stacks = 0;
    for held in items
        .iter()
        .skip(FILTER_SLOTS)
        .take(MACHINE_UPGRADES)
        .flatten()
    {
        if held.item() == keys.speed_upgrade {
            speed += 1;
        }
        if held.item() == keys.stack_upgrade {
            stacks += 1;
        }
    }
    let filter = items
        .iter()
        .take(FILTER_SLOTS)
        .flatten()
        .map(|held| resource_key(host, held))
        .collect();
    (speed, stacks, filter)
}

/// An importer's or exporter's tick: every [`runtime::work_interval`] server
/// ticks one work pass moves items between the neighbour the machine faces and
/// the network's disks, all in one transaction.
fn machine_tick(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    kind: Kind,
    entity: &mut ModBlockEntityView<'_>,
) {
    let Some(face) = facing_at(host, pos) else {
        return;
    };
    let (speed, stacks, filter) = machine_slots(host, &entity.items);
    let interval = runtime::work_interval(speed);
    // Upstream's throttled ticker counts every tick, online or not.
    let key = (host.dimension().to_owned(), pos);
    let due = with_core(|core| {
        let ticks = core.work.entry(key).or_insert(0);
        let due = runtime::work_due(*ticks, interval);
        *ticks = ticks.wrapping_add(1);
        due
    });
    if !due {
        return;
    }
    let net = network_at(host, pos);
    if !net.online() {
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    // The pass's charge, upstream's `stored >= getEnergyUsage()` gate and its
    // `doWork` draw: 2 FE plus 4 per speed upgrade and 16 per stack upgrade.
    let fit = Fit {
        speed,
        stack: stacks,
        ..Fit::default()
    };
    if !pay(host, level, &net, runtime::usage(kind, fit, 0)) {
        return;
    }
    let target = neighbour(pos, face);
    let storages = storages(host, level, &net);
    let mut disks = storages.disks();
    stamp(host, &mut disks);
    let work = Work {
        level,
        target,
        side: face.opposite(),
        filter: &filter,
        quota: runtime::transfer_quota(stacks),
    };
    let _ = host.transaction(|host, tx| {
        match kind {
            Kind::Importer => importer_pass(host, tx, &work, &mut disks),
            Kind::Exporter => exporter_pass(host, tx, &work, &mut disks),
            _ => 0,
        };
        let dimension = host.dimension().to_owned();
        storages.write_back(host, tx, level, &dimension, &disks);
        Ok::<(), mod_api::PlayerDataRefusal>(())
    });
}

/// One machine work pass's inputs: the neighbour it works on (its position and
/// the side of that block the machine reaches it through), the filter entries
/// and how much one pass may move.
struct Work<'a> {
    level: LevelRef,
    target: [i32; 3],
    side: Face,
    filter: &'a [String],
    quota: u32,
}

/// One importer work pass: take up to `quota` of the first resource the filter
/// allows out of the neighbour's container and put it on the network
/// (`ImporterTransferStrategyImpl`); what the network cannot take stays in the
/// source.
fn importer_pass(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    work: &Work<'_>,
    disks: &mut [Disk<Net>],
) -> u32 {
    let Some(handler) =
        work.level
            .capability(host, &ITEMS, work.target, Some(direction(work.side)))
    else {
        return 0;
    };
    let mut source: Vec<Option<(String, u32)>> = Vec::new();
    for slot in 0..handler.size(host) {
        let entry = handler.resource(host, slot).map(|resource| {
            let key = resource
                .to_stack(1)
                .map_or_else(String::new, |stack| resource_key(host, &stack));
            (key, handler.amount(host, slot))
        });
        source.push(entry);
    }
    let Some((slot, _, amount)) = runtime::import_plan(&source, work.filter, work.quota) else {
        return 0;
    };
    let Some(resource) = handler.resource(host, slot) else {
        return 0;
    };
    let taken = handler.extract(host, tx, slot, &resource, amount);
    if taken == 0 {
        return 0;
    }
    let Some(stack) = resource.to_stack(taken) else {
        let _ = handler.insert(host, tx, slot, &resource, taken);
        return 0;
    };
    let Some(left) = insert(disks, Net::of(host, &stack)) else {
        return taken;
    };
    let left_count = left.count();
    if left_count > 0 {
        let _ = handler.insert(host, tx, slot, &resource, left_count);
    }
    taken - left_count
}

/// One exporter work pass: push the first filter entry the network holds into
/// the neighbour's container (`ExporterTransferStrategyImpl`), telling each
/// filter entry in turn; what the destination refuses goes back on the
/// network.
fn exporter_pass(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    work: &Work<'_>,
    disks: &mut [Disk<Net>],
) -> u32 {
    let Some(handler) =
        work.level
            .capability(host, &ITEMS, work.target, Some(direction(work.side)))
    else {
        return 0;
    };
    let held: Vec<(String, u64)> = runtime::aggregate(disks)
        .iter()
        .map(|entry| (entry.key(), u64::from(entry.count())))
        .collect();
    let Some((key, amount)) = runtime::export_plan(work.filter, &held, work.quota) else {
        return 0;
    };
    let Some(taken) = extract(disks, &key, amount) else {
        return 0;
    };
    let resource = ItemResource::of(taken.stack());
    let went = handler.insert_any(host, tx, &resource, taken.count());
    if went < taken.count() {
        let _ = insert(disks, taken.with_count(taken.count() - went));
    }
    went
}

/// Every cache key a set of drives can hold.
fn drive_keys(dimension: &str, drives: &[[i32; 3]]) -> Vec<DiskKey> {
    drives
        .iter()
        .flat_map(|drive| (0..DRIVE_SLOTS).map(move |slot| (dimension.to_owned(), *drive, slot)))
        .collect()
}

// --- a storage block's contents on its item (slice 17) ---------------------

/// The capacity of a storage block tier, for the one storage node a grid reads.
/// The creative tier's capacity is `Unlimited` (upstream's null).
fn storage_block_capacity_of(tier: usize) -> DiskCapacity {
    runtime::storage_block_disk_capacity(STORAGE_BLOCKS[tier])
        .expect("every declared storage block has a capacity")
}

/// A storage block item was placed: seed the block entity's saved storage with
/// the component the item carried, so a block broken with items keeps them.
/// An item with no component is an empty block.
fn seed_storage_block(host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
    let Some(tier) = keys()
        .storage_block_items
        .iter()
        .position(|item| *item == event.stack.item())
    else {
        return;
    };
    let saved = event.stack.get(&StorageComponent);
    let mut disk = Disk::with_capacity(storage_block_capacity_of(tier));
    if let Some(saved) = saved {
        let (stored, times) = stored_with_times(&*host, &saved.stacks, &saved.times);
        disk.set_entries(stored);
        disk.set_times(times);
    }
    // Seed the cache; the block's own tick flushes it into its saved payload.
    with_core(|core| {
        core.blocks
            .insert((host.dimension().to_owned(), event.pos), disk);
    });
    // In creative the stack is kept, so the payload just delivered comes off
    // the hand — but only when the whole stack was the placed unit. In survival
    // the engine consumes that unit and every other unit keeps its own payload.
    let creative =
        event.placer.and_then(|player| player.game_mode(&*host)) == Some(GameMode::Creative);
    if runtime::placed_hand(creative, event.stack.count()) == runtime::PlacedHand::StripPlaced {
        strip_storage_from_hand(host, event.placer, event.stack);
    }
}

/// Clear the `refinedstorage:storage` component from the hand that placed a
/// creative storage block, so the same payload cannot be delivered twice.
fn strip_storage_from_hand(
    host: &mut dyn ServerHost,
    placer: Option<PlayerRef>,
    stack: &ItemStack,
) {
    let Some(player) = placer else {
        return;
    };
    let Some(slot) = hand_holding(host, &player, stack) else {
        return;
    };
    let Some(patch) = stack.components() else {
        return;
    };
    let mut patch = patch.as_nbt().clone();
    if field(&patch, COMPONENT).is_none() {
        return;
    }
    patch = without_key(&patch, COMPONENT);
    let mut stripped = stack.clone();
    if stripped.set_components(patch).is_err() || stripped == *stack {
        return;
    }
    let _ = host.transaction(|host, _tx| player.set_inventory_slot(host, slot, Some(stripped)));
}

// --- the storage block's drop (slice 17) -----------------------------------

/// The loot tables of the five storage blocks, as the engine names them in the
/// dispatched `loot_drops` hook (`<namespace>:blocks/<id>`).
/// The portable grid's loot table (slice 26): a break of it rolls the block item,
/// which then rides the disk and the energy.
const PORTABLE_TABLE: &str = "refinedstorage:blocks/portable_grid";
const STORAGE_TABLES: [&str; 5] = [
    "refinedstorage:blocks/1k_storage_block",
    "refinedstorage:blocks/4k_storage_block",
    "refinedstorage:blocks/16k_storage_block",
    "refinedstorage:blocks/64k_storage_block",
    "refinedstorage:blocks/creative_storage_block",
];

/// Upstream's `StorageBlockLootItemFunction`: the block item a player gets on a
/// break carries the block's storage. This pin dispatches `loot_drops` for a
/// break, so the transfer happens here — read the cache the tick keeps flushed,
/// put its `refinedstorage:storage` component on the drop, and supply the item
/// if the loot table was not asked.
pub(crate) fn on_loot_drops(host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
    if event.context.table == PORTABLE_TABLE {
        let Some((pos, _state)) = event.context.block else {
            return;
        };
        let dimension = event.context.dimension.to_owned();
        if let Some((disk, energy)) = take_portable_payload(&dimension, pos) {
            apply_portable_payload(&*host, event.drops, disk, energy);
        }
        return;
    }
    let Some(tier) = STORAGE_TABLES
        .iter()
        .position(|table| *table == event.context.table)
    else {
        return;
    };
    let Some((pos, _state)) = event.context.block else {
        return;
    };
    let disk = with_core(|core| {
        core.blocks
            .remove(&(event.context.dimension.to_owned(), pos))
    })
    .unwrap_or_else(|| Disk::with_capacity(storage_block_capacity_of(tier)));
    let (stacks, times) = saved_stacks(&*host, &disk);
    let mut patch = Compound::new();
    patch.insert(
        COMPONENT.into(),
        StorageComponent.encode(SavedDisk {
            capacity: Some(disk.capacity()),
            stacks,
            times,
        }),
    );
    let item = keys().storage_block_items[tier];
    if let Some(drop) = event.drops.iter_mut().find(|drop| drop.item() == item) {
        let _ = drop.apply_components(&patch);
    } else if let Some(mut stack) = ItemStack::new(item, 1) {
        let _ = stack.apply_components(&patch);
        event.drops.push(stack);
    }
}

// --- a broken machine's slots on its item (slice 10) -----------------------

/// A player is breaking a block: when it is a machine that owns its slots, take
/// them out of the block entity **before** the removal, so the engine's own
/// container spill finds nothing, and hold them for this break's `block_drops`.
///
/// The clear is verified: if any slot still holds something afterwards (a
/// refused write), nothing is recorded and the engine's spill is the fallback —
/// a machine's items are never both carried and spilled.
/// Empty the machine's own slots into the pending carry, in one transaction,
/// and record them only when the read-back says they are gone. Called from
/// `on_destroyed_by_player`, once the break is known to hand an item over
/// (`runtime::break_plan`), so a break that hands nothing over keeps its
/// container and the engine's own spill carries it.
fn take_contents(host: &mut dyn ServerHost, pos: [i32; 3], kind: Kind) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let count = kind.own_slots() as u32;
    let held: Vec<Option<ItemStack>> = (0..count)
        .map(|slot| entity.item_slot(&*host, slot).ok().flatten())
        .collect();
    let Some(carried) = runtime::carry(&held) else {
        return;
    };
    let mut slots = Vec::with_capacity(carried.len());
    let mut stacks = Vec::with_capacity(carried.len());
    for (slot, stack) in carried {
        let Some(mut entry) = stack.to_nbt(&*host) else {
            return;
        };
        let Ok(byte) = i8::try_from(slot) else {
            return;
        };
        entry.insert("Slot".into(), Tag::Byte(byte));
        slots.push((slot, entry));
        stacks.push((slot, stack));
    }
    let cleared = host
        .transaction(|host, tx| {
            for slot in 0..count {
                entity.set_item_slot(host, tx, slot, None)?;
            }
            Ok::<(), BlockEntityItemError>(())
        })
        .is_ok();
    let emptied = (0..count).all(|slot| matches!(entity.item_slot(&*host, slot), Ok(None)));
    if !cleared || !emptied {
        // The write was refused: the slots stay where they were and the engine's
        // container spill carries them, as it did before this slice.
        return;
    }
    with_core(|core| {
        core.carried = Some(Carried {
            dimension: host.dimension().to_owned(),
            pos,
            tick: core.ticks,
            slots,
            stacks,
        });
    });
}

/// The block's own drop: put the pending carry on it as a **fresh** payload —
/// this port's `RefinedStorageContents` under vanilla's `block_entity_data` —
/// when the item is there. The pre-removal snapshot is not copied: its `Items`
/// list is what the engine has already spilled, and carrying vanilla's `Items`
/// would hand the player both.
///
/// The slots were taken at a break the platform said would hand an item over
/// (`on_destroyed_by_player`'s `will_harvest`). Should that item still not be in
/// the list — another mod emptied the loot, a table lost its pool — the taken
/// slots go back on the ground as the items they were: a break either transfers
/// them or drops them, never neither.
pub(crate) fn on_block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
    let Some(block) = level.state_block(event.state) else {
        return Flow::Continue;
    };
    let Some(kind) = Kind::from_block(block) else {
        return Flow::Continue;
    };
    // This pin's `block_drops` hook is not the one fired for a storage block's
    // break; the contents travel on the drop through `on_loot_drops` below.
    if kind == Kind::PortableGrid {
        let dimension = event.dimension.key().id().to_owned();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let item = keys().portable_grid_item;
        // Only a drop that carries the block item can carry the payload; the
        // pending entry stays otherwise (and the TTL prunes it).
        if event.drops.iter().any(|drop| drop.stack.item() == item)
            && let Some((disk, energy)) = take_portable_payload(&dimension, pos)
        {
            let patch = portable_patch(disk.as_ref(), energy);
            if let Some(drop) = event
                .drops
                .iter_mut()
                .find(|drop| drop.stack.item() == item)
            {
                let _ = drop.stack.apply_components(&patch);
            }
        }
        return Flow::Continue;
    }
    if !kind.carries_contents() {
        return Flow::Continue;
    }
    let dimension = event.dimension.key().id().to_owned();
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let Some(carried) = with_core(|core| {
        core.carried
            .as_ref()
            .filter(|carried| carried.dimension == dimension && carried.pos == pos)
            .map(|carried| (carried.slots.clone(), carried.stacks.clone()))
    }) else {
        return Flow::Continue;
    };
    let Some(item) = keys().item_of(kind) else {
        return Flow::Continue;
    };
    let (slots, stacks) = carried;
    with_core(|core| core.carried = None);
    let restored = runtime::restore(&slots, kind.own_slots());
    if restored.is_empty() {
        return Flow::Continue;
    }
    let present = event.drops.iter().any(|drop| drop.stack.item() == item);
    match runtime::carry_plan(present) {
        runtime::CarryPlan::OnTheItem => {
            let list = restored
                .into_iter()
                .map(|(_, entry)| Tag::Compound(entry))
                .collect();
            let data = Tag::Compound(Compound::from([
                ("id".into(), Tag::String(BE_TYPE.into())),
                (CONTENTS_KEY.into(), Tag::List(list)),
            ]));
            let mut patch = Compound::new();
            patch.insert(BLOCK_ENTITY_DATA.into(), data);
            for drop in event.drops.iter_mut() {
                if drop.stack.item() == item {
                    let _ = drop.stack.apply_components(&patch);
                }
            }
        }
        runtime::CarryPlan::BackOnTheGround => {
            // The engine's own spill position and delay (`Block.popResource`:
            // the block's centre, ten ticks before pickup), so a player who
            // breaks the machine finds what it held where vanilla would put it.
            let at = [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 0.5,
                f64::from(pos[2]) + 0.5,
            ];
            for (_, stack) in runtime::restore(&stacks, kind.own_slots()) {
                event.drops.push(ItemDrop::new(stack, at, [0.0; 3], 10));
            }
        }
    }
    Flow::Continue
}

/// The three machines' item Part: a placed machine takes back the slots its
/// item carried (upstream's `BlockEntityWithDrops` in reverse —
/// `applyImplicitComponents`), because the engine applies
/// `minecraft:block_entity_data` only through `canonical()`, which knows
/// vanilla's types alone.
struct CarriedContents;

#[mod_api::horizon_part]
impl ItemPart for CarriedContents {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(kind) = keys().kind_of_item(event.stack.item()) else {
            return;
        };
        if kind == Kind::StorageBlock {
            seed_storage_block(host, event);
            return;
        }
        let Some(carried) = contents_of(event.stack) else {
            return;
        };
        let decoded: Vec<(u32, ItemStack)> = carried
            .iter()
            .filter_map(|(slot, entry)| Some((*slot, ItemStack::from_nbt(&*host, entry)?)))
            .collect();
        let stored = runtime::restore(&decoded, kind.own_slots());
        if stored.is_empty() {
            return;
        }
        let Some(level) = event
            .placer
            .and_then(|player| player.level(&*host))
            .or_else(|| host.level(host.dimension()))
        else {
            return;
        };
        let pos = event.pos;
        let Some(entity) = host.block_entity(level, pos) else {
            return;
        };
        let wrote = host
            .transaction(|host, tx| {
                for (slot, stack) in &stored {
                    entity.set_item_slot(host, tx, *slot, Some(stack.clone()))?;
                }
                Ok::<(), BlockEntityItemError>(())
            })
            .is_ok();
        if !wrote {
            return;
        }
        // The payload is the *placed unit's*, and `event.stack` is the stack
        // before the engine takes that unit off (`onBlockPlacedBy` runs before
        // stack consumption). Survival therefore needs no write at all: the
        // engine takes the one unit and every unit it did not place keeps its
        // own payload. Creative keeps the stack, so a payload that has now been
        // delivered comes off — but only when the placed unit was the whole
        // stack: with two units in hand the second is a machine of its own, and
        // stripping it would destroy its contents.
        let creative =
            event.placer.and_then(|player| player.game_mode(&*host)) == Some(GameMode::Creative);
        if runtime::placed_hand(creative, event.stack.count()) == runtime::PlacedHand::StripPlaced {
            strip_contents(host, event.placer, event.stack);
        }
    }
}

/// The slots a placed item carries: each entry of `RefinedStorageContents`, with
/// the slot it names. A payload naming another type, or no payload at all, is
/// nothing.
fn contents_of(stack: &ItemStack) -> Option<Vec<(u32, Compound)>> {
    let patch = stack.components()?.as_nbt();
    let Some(Tag::Compound(data)) = field(patch, BLOCK_ENTITY_DATA) else {
        return None;
    };
    match field(data, "id") {
        Some(Tag::String(id)) if id.to_string_lossy() == BE_TYPE => {}
        _ => return None,
    }
    let Some(Tag::List(entries)) = field(data, CONTENTS_KEY) else {
        return None;
    };
    Some(
        entries
            .iter()
            .filter_map(|entry| {
                let Tag::Compound(entry) = entry else {
                    return None;
                };
                let Some(Tag::Byte(slot)) = field(entry, "Slot") else {
                    return None;
                };
                Some((u32::from(u8::try_from(*slot).ok()?), entry.clone()))
            })
            .collect(),
    )
}

/// Take the contents off the stack that was placed, so a creative placement
/// cannot restore them again. The whole `minecraft:block_entity_data` goes when
/// this port's list is all it held.
///
/// The hand is **found**, never assumed: `on_block_placed_by` does not name it,
/// and a write into the main hand for a placement from the off hand would
/// destroy that hand's item and duplicate this one. Only called for a placement
/// whose payload is spent (`runtime::PlacedHand::StripPlaced`).
fn strip_contents(host: &mut dyn ServerHost, placer: Option<PlayerRef>, stack: &ItemStack) {
    let Some(player) = placer else {
        return;
    };
    let Some(slot) = hand_holding(host, &player, stack) else {
        return;
    };
    let Some(patch) = stack.components() else {
        return;
    };
    let mut patch = patch.as_nbt().clone();
    let Some(Tag::Compound(data)) = field(&patch, BLOCK_ENTITY_DATA) else {
        return;
    };
    let kept = without_key(data, CONTENTS_KEY);
    if kept.iter().all(|(key, _)| key.to_string_lossy() == "id") {
        // This port's list was all the component held: the whole component goes,
        // and an empty patch is the right answer (it clears the stack's
        // components) — not a reason to leave the payload on it.
        patch = without_key(&patch, BLOCK_ENTITY_DATA);
    } else {
        patch.insert(BLOCK_ENTITY_DATA.into(), Tag::Compound(kept));
    }
    let mut stripped = stack.clone();
    if stripped.set_components(patch).is_err() || stripped == *stack {
        return;
    }
    let _ =
        host.transaction(|host, _tx| player.set_inventory_slot(host, slot, Some(stripped.clone())));
}

/// The inventory slot of the hand holding `stack`: the hotbar slot the player
/// holds, else the off-hand slot (40). `None` when neither hand holds it — a
/// dispenser's placement, or a copy that no longer matches.
fn hand_holding(host: &mut dyn ServerHost, player: &PlayerRef, stack: &ItemStack) -> Option<u32> {
    Hand::BOTH.into_iter().find_map(|hand| {
        let slot = held_slot(&*host, player, hand)?;
        let here = ItemPlace::PlayerHand {
            player: player.uuid(),
            hand,
        }
        .stack(host)?;
        (here == *stack).then_some(slot)
    })
}

/// A compound without `name`, in the order it had.
fn without_key(data: &Compound, name: &str) -> Compound {
    data.iter()
        .filter(|(key, _)| key.to_string_lossy() != name)
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

// --- the port's cross-hook state ------------------------------------------

/// Everything in the cache is derived from loaded blocks and their block
/// entities, so a new world drops it.
#[derive(Default)]
struct Core {
    /// Each loaded drive slot that holds a storage disk.
    disks: HashMap<DiskKey, Disk<Net>>,
    /// Each drive's and grid's comparator answer, by dimension and position:
    /// what the block's last tick computed, so the block part can answer a
    /// comparator, and a change can tell the comparators beside it to read
    /// again (a disk's contents change without the block state changing).
    comparators: HashMap<(String, [i32; 3]), u32>,
    /// Each loaded storage block's own storage, by dimension and position.
    /// The block's tick flushes changes into its saved payload.
    blocks: HashMap<(String, [i32; 3]), Disk<Net>>,
    /// Disk caches a grid changed and their drive has not written back yet.
    dirty: HashSet<DiskKey>,
    /// Each grid's transient search, by dimension and position (upstream's
    /// search box is the client's; a mod's screen has no text field yet, so
    /// `/refinedstorage filter` sets it).
    filters: HashMap<(String, [i32; 3]), String>,
    /// Each grid's sort order, by dimension and position: upstream keeps it in
    /// the menu's sorting side buttons, which the pin's mod screen cannot draw,
    /// so `/refinedstorage grid <pos> sort` writes it here.
    sorts: HashMap<(String, [i32; 3]), runtime::SortOrder>,
    /// Each grid's page, by dimension and position: upstream scrolls the view
    /// with a scrollbar widget the pin's mod screen cannot draw, so
    /// `/refinedstorage grid <pos> page` writes it here.
    pages: HashMap<(String, [i32; 3]), runtime::Page>,
    /// Each grid's whole view size at its last tick (every entry, not only the
    /// page), so the `page` command can print and check the page count.
    page_totals: HashMap<(String, [i32; 3]), usize>,
    /// Each grid's view type and autocraftable filter, by dimension and
    /// position: upstream keeps them in the menu's side buttons, which the
    /// pin's mod screen cannot draw, so `/refinedstorage grid <pos> view|filter`
    /// writes them here (as it does the sort order and the page).
    views: HashMap<(String, [i32; 3]), runtime::GridView>,
    /// The `active` state each grid was last written with.
    active: HashMap<(String, [i32; 3]), bool>,
    /// The `powered` state each detector was last written with (slice 19).
    detector_powered: HashMap<(String, [i32; 3]), bool>,
    /// The detector screen's amount field (slice 39, client): what was typed
    /// and whether it has the focus. One menu is open at a time.
    detector_field: DetectorField,
    /// Each detector's last-read configuration and network comparison (slice 19),
    /// which `/refinedstorage info` parses back.
    detector_state: HashMap<(String, [i32; 3]), DetectorState>,
    /// Each monitor's last-read state (slice 20), which `/refinedstorage info`
    /// parses back and the client renderer draws.
    monitor_state: HashMap<(String, [i32; 3]), MonitorState>,
    /// The server ticks each machine has seen, so its work falls every
    /// `work_interval` of them (upstream's throttled ticker).
    work: HashMap<(String, [i32; 3]), u64>,
    /// What each open view currently shows: the network stock it has already
    /// promised its players (`view_with`). Two views of one network never show
    /// the same items, so neither can hand them out twice, whether they are a
    /// grid block or a wireless grid's menu; two networks keep separate stock.
    promises: Promises,
    /// The wireless grids whose menu is open: the player and window id, the
    /// transmitter it is bound to and what it last showed.
    menus: HashMap<(u128, i32), OpenGrid>,
    /// The server ticks this world has seen, counted on `server_tick`: the tick
    /// counter the energy readout prints, so a fall over N ticks can be checked
    /// against N ticks rather than against a wall clock.
    ticks: u64,
    /// The slots a machine broken this tick held, waiting for that break's own
    /// `block_drops` (slice 10). One entry: two player breaks cannot interleave
    /// inside one `destroyBlock`.
    carried: Option<Carried>,
    /// A broken portable grid's disk and energy, waiting for that break's drop
    /// (slice 26): the block's saved data goes away with it, so the drop item
    /// is the only copy.
    portable: Option<PortableCarried>,
}

/// What a broken portable grid hands its drop: the disk it held and the energy
/// its buffer had, both as the item's own components.
#[derive(Clone)]
struct PortableCarried {
    dimension: String,
    pos: [i32; 3],
    tick: u64,
    disk: Option<Compound>,
    energy: u32,
}

/// The detector screen's amount field (slice 39, client): the text being typed
/// and whether a click focused it. The committed value travels to the server as
/// a menu button id, so the text itself never leaves the client.
#[derive(Clone, Debug, Default)]
struct DetectorField {
    text: String,
    focused: bool,
}

/// A detector's last-read configuration and comparison (slice 19), cached by
/// its tick so `/refinedstorage info` can report the parsed values.
#[derive(Clone)]
struct DetectorState {
    resource: String,
    threshold: u64,
    mode: DetectorMode,
    fuzzy: bool,
    in_network: u64,
    powered: bool,
}

/// What a broken machine's drop carries: where it broke, which tick, and the
/// slots it held — as the item NBT `block_drops` puts on the drop, and as the
/// stacks its fallback spawns.
struct Carried {
    dimension: String,
    pos: [i32; 3],
    tick: u64,
    slots: Vec<(u32, Compound)>,
    stacks: Vec<(u32, ItemStack)>,
}

static CORE: Mutex<Option<Core>> = Mutex::new(None);

fn with_core<R>(f: impl FnOnce(&mut Core) -> R) -> R {
    let mut guard = CORE
        .lock()
        .expect("the disk cache lock is held for one call");
    f(guard.get_or_insert_with(Core::default))
}

/// A world opened: start its cache empty.
pub(crate) fn reset() {
    let mut guard = CORE
        .lock()
        .expect("the disk cache lock is held for one call");
    *guard = Some(Core::default());
}

/// A world closed: drop everything derived from it.
pub(crate) fn on_world_lifecycle(phase: WorldPhase) {
    if matches!(
        phase,
        WorldPhase::WorldOpenFailed | WorldPhase::WorldCloseFinal | WorldPhase::WorldCloseFailed
    ) {
        let mut guard = CORE
            .lock()
            .expect("the disk cache lock is held for one call");
        *guard = None;
    }
}

// --- player interaction ----------------------------------------------------

/// A storage disk right-clicked onto a drive goes into its first free slot;
/// every other click is left to the block (the menu opens).
pub(crate) fn on_right_click_block(
    host: HostSide<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Flow {
    let HostSide::Server(host) = host else {
        return Flow::Continue;
    };
    let pos = event.click.pos;
    // A wireless grid right-clicked onto a transmitter binds it. The block's
    // own use would open the transmitter's upgrade menu first (the game runs
    // the block's `use_item_on` before the item's `use_on`), so the binding is
    // the click's, as the disk onto a drive is.
    if kind_at(host, pos) == Some(Kind::WirelessTransmitter)
        && let Some(held) = event.click.stack
        && held.item() == keys().wireless_grid
    {
        bind_grid(host, event.click.player, event.click.hand, pos, held);
        return Flow::Cancel;
    }
    // A portable grid block opens its own view on a right click; sneak-use
    // with the item in hand is the placement and is left alone.
    if kind_at(host, pos) == Some(Kind::PortableGrid) {
        let sneaking = host
            .player(event.click.player)
            .and_then(|player| player.entity().is_shift_key_down(host))
            .unwrap_or(false);
        let holding = event
            .click
            .stack
            .is_some_and(|held| held.item() == keys().portable_grid_item);
        if !(sneaking && holding) {
            let dimension = host.dimension().to_owned();
            open_portable_menu(host, event.click.player, Holder::Block { dimension, pos });
            return Flow::Cancel;
        }
        return Flow::Continue;
    }
    // A crafting grid opens its own menu on a right click; sneak-use with the
    // item in hand is the placement and is left alone. Every dyed crafting
    // grid's item is one too (the item id is the block id).
    if kind_at(host, pos) == Some(Kind::CraftingGrid) {
        let sneaking = host
            .player(event.click.player)
            .and_then(|player| player.entity().is_shift_key_down(host))
            .unwrap_or(false);
        let holding = event.click.stack.is_some_and(|held| {
            held.item() == keys().crafting_grid_item
                || Kind::from_block(&held.item().id(&*host)) == Some(Kind::CraftingGrid)
        });
        if !(sneaking && holding) {
            let dimension = host.dimension().to_owned();
            open_crafting_menu(host, event.click.player, dimension, pos);
            return Flow::Cancel;
        }
        return Flow::Continue;
    }
    // The pattern grid opens its own menu the same way (slice 28; every dyed
    // pattern grid's item is one too).
    if kind_at(host, pos) == Some(Kind::PatternGrid) {
        let sneaking = host
            .player(event.click.player)
            .and_then(|player| player.entity().is_shift_key_down(host))
            .unwrap_or(false);
        let holding = event.click.stack.is_some_and(|held| {
            held.item() == keys().pattern_grid_item
                || Kind::from_block(&held.item().id(&*host)) == Some(Kind::PatternGrid)
        });
        if !(sneaking && holding) {
            let dimension = host.dimension().to_owned();
            open_pattern_menu(host, event.click.player, dimension, pos);
            return Flow::Cancel;
        }
        return Flow::Continue;
    }
    if kind_at(host, pos) != Some(Kind::DiskDrive) {
        return Flow::Continue;
    }
    let Some(held) = event.click.stack else {
        return Flow::Continue;
    };
    if !is_disk(held) {
        return Flow::Continue;
    }
    let mut one = held.clone();
    let _ = one.set_count(1);
    match insert_disk(host, pos, one, event.click.player, event.click.hand, held) {
        DiskInsertion::Inserted => tell(host, event.click.player, "Storage disk inserted."),
        DiskInsertion::Full => tell(host, event.click.player, "The disk drive is full."),
        DiskInsertion::Refused => tell(
            host,
            event.click.player,
            "The disk did not go in: the drive and the hand could not be written together.",
        ),
    }
    // Either way the click is the drive's: the menu must not open behind a
    // disk that was placed.
    Flow::Cancel
}

/// What a disk click did; the insertion either commits both writes or neither.
enum DiskInsertion {
    Inserted,
    /// Every drive slot held a disk.
    Full,
    /// A write was refused (a stale drive, a dead player, a slot the hand no
    /// longer has): the transaction aborted, so neither side moved.
    Refused,
}

/// Why a disk insertion wrote nothing. The transaction rolls back on either,
/// which is the point: a disk in the drive with nothing taken from the hand
/// duplicates the disk, and a decremented hand with no disk in the drive
/// destroys one.
#[derive(Debug)]
enum DiskRefusal {
    /// Every drive slot held a disk.
    NoSlot,
    /// A write was refused (a stale drive, a dead player, a hand that no longer
    /// has the slot): the transaction aborted, so neither side moved.
    WriteRefused,
}

/// Put `one` in the drive's first free slot **and** take it from the hand that
/// clicked, in one transaction (slice 13): both writes commit or neither does.
/// The hand is the click's own — a disk in the off hand is taken from the off
/// hand, not from whatever the main hand happens to hold.
fn insert_disk(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    one: ItemStack,
    player: u128,
    hand: Hand,
    held: &ItemStack,
) -> DiskInsertion {
    let Some(level) = host.level(host.dimension()) else {
        return DiskInsertion::Refused;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return DiskInsertion::Refused;
    };
    let Some(actor) = host.player(player) else {
        return DiskInsertion::Refused;
    };
    let Some(hand_slot) = held_slot(&*host, &actor, hand) else {
        return DiskInsertion::Refused;
    };
    // The stack the hand keeps: one disk fewer, or an empty hand.
    let left = match runtime::after_taking_one(held.count()) {
        Some(count) => {
            let mut rest = held.clone();
            let _ = rest.set_count(count);
            Some(rest)
        }
        // Nothing held: nothing to take, so nothing is inserted either.
        None if held.count() == 0 => return DiskInsertion::Refused,
        None => None,
    };
    let wrote = host.transaction(|host, tx| {
        let slot = (0..DRIVE_SLOTS)
            .find(|slot| matches!(entity.item_slot(&*host, *slot as u32), Ok(None)))
            .ok_or(DiskRefusal::NoSlot)?;
        entity
            .set_item_slot(host, tx, slot as u32, Some(one.clone()))
            .map_err(|_| DiskRefusal::WriteRefused)?;
        actor
            .set_inventory_slot(host, hand_slot, left.clone())
            .map_err(|_| DiskRefusal::WriteRefused)?;
        Ok(())
    });
    match wrote {
        Ok(()) => DiskInsertion::Inserted,
        Err(DiskRefusal::NoSlot) => DiskInsertion::Full,
        Err(_) => DiskInsertion::Refused,
    }
}

/// Read a portable grid's disk and energy before its removal, and hold them
/// for the break's own drop.
fn take_portable(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(data) = entity.data(&*host) else {
        return;
    };
    let disk = match field(&data, PORTABLE_DISK_KEY) {
        Some(Tag::Compound(disk)) if !disk.is_empty() => Some(disk.clone()),
        _ => None,
    };
    let energy = match field(&data, ENERGY_KEY) {
        Some(Tag::Int(energy)) => u32::try_from(*energy).unwrap_or(0),
        _ => 0,
    };
    if disk.is_none() && energy == 0 {
        return;
    }
    let dimension = host.dimension().to_owned();
    let tick = with_core(|core| core.ticks);
    with_core(|core| {
        core.portable = Some(PortableCarried {
            dimension,
            pos,
            tick,
            disk,
            energy,
        })
    });
}

/// Take the pending payload of a portable grid broken at this position, once.
fn take_portable_payload(dimension: &str, pos: [i32; 3]) -> Option<(Option<Compound>, u32)> {
    with_core(|core| {
        let carried = core.portable.take()?;
        if carried.dimension != dimension || carried.pos != pos {
            core.portable = Some(carried);
            return None;
        }
        Some((carried.disk, carried.energy))
    })
}

/// The components a portable grid's payload is written as: its disk and its
/// charge, both read back by the item form.
fn portable_patch(disk: Option<&Compound>, energy: u32) -> Compound {
    let mut patch = Compound::new();
    if let Some(disk) = disk {
        patch.insert(PORTABLE_DISK_COMPONENT.into(), Tag::Compound(disk.clone()));
    }
    if energy > 0 {
        patch.insert(
            ENERGY_COMPONENT.into(),
            Tag::Int(i32::try_from(energy).unwrap_or(i32::MAX)),
        );
    }
    patch
}

/// Put a portable grid's payload on its own dropped item, or hand the disk to
/// the ground when no item of the grid is in the list (never discards it).
fn apply_portable_payload(
    host: &dyn Host,
    drops: &mut Vec<ItemStack>,
    disk: Option<Compound>,
    energy: u32,
) {
    let item = keys().portable_grid_item;
    let patch = portable_patch(disk.as_ref(), energy);
    if let Some(drop) = drops.iter_mut().find(|drop| drop.item() == item) {
        let _ = drop.apply_components(&patch);
        return;
    }
    if let Some(stack) = disk.and_then(|disk| ItemStack::from_nbt(host, &disk)) {
        drops.push(stack);
    }
}

fn tell(host: &mut dyn ServerHost, uuid: u128, line: &str) {
    if let Some(player) = host.player(uuid) {
        let _ = player.tell(host, Text::literal(line));
    }
}

// --- commands --------------------------------------------------------------

/// `/refinedstorage info|filter|wireless` (`register_commands`).
pub(crate) fn on_register_commands(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("refinedstorage info <pos:block_pos>"));
    // The grid search both sets and clears, so every form mutates: an
    // operator command (review fix, PR #1666 item 1), declared here and
    // re-checked in the body (`runtime::may_mutate_network`), like the
    // energy writes below.
    event.commands.push(Command::op(
        "refinedstorage filter <pos:block_pos> [text:text]",
        runtime::MUTATING_COMMAND_LEVEL,
    ));
    // The use a wireless grid will make: does this player, here, reach the
    // network this transmitter exposes? (Upstream asks the same question through
    // `NetworkItemPlayerValidator`; with no wireless grid in the package yet,
    // this is how the rule is exercised.)
    event.commands.push(Command::new(
        "refinedstorage wireless <pos:block_pos> <dimension:dimension>",
    ));
    // The binding a wireless grid carries, read back from the item component
    // (upstream shows it in the item's tooltip; a mod item's tooltip is a
    // client hook this port does not subscribe, so the readout is a command,
    // like `/refinedstorage info`).
    event.commands.push(Command::new("refinedstorage bound"));
    // The relay's storage pass-through (slice 16): upstream toggles this on a
    // GUI side button the pin cannot draw, so the same flag is read and written
    // as a block state property by a command, like `/refinedstorage filter`.
    // Split by form (review fix, PR #1666 item 1): the bare readout stays a
    // level-0 usage, while the form that carries a state writes the block
    // property, so it is an operator usage — usages of one command merge
    // into one tree and each keeps its own level. The body re-checks a
    // toggle (`runtime::may_mutate_network`).
    event
        .commands
        .push(Command::new("refinedstorage relay <pos:block_pos>"));
    event.commands.push(Command::op(
        "refinedstorage relay <pos:block_pos> [state:text]",
        runtime::MUTATING_COMMAND_LEVEL,
    ));
    // The storage monitor's parsed readout, insert and extract (slice 20, repaired
    // in slice 21): its upstream filter slot and front-face clicks are a GUI the
    // pin cannot draw, so the same rules are exercised here, like
    // `/refinedstorage relay`. Both trailing arguments are `word`, not `text`:
    // `native_server.rs:usage_nodes` refuses a greedy `text` that is not last, so
    // the old `[action:text] [arg:text]` usage was never registered (defect fixed
    // under `## Upstream defects fixed` in notes.md). Split by form like the
    // relay: the bare readout is level 0, the insert/extract form writes the
    // network from any coordinates, so it is an operator usage, re-checked
    // in the body before any item moves.
    event
        .commands
        .push(Command::new("refinedstorage monitor <pos:block_pos>"));
    event.commands.push(Command::op(
        "refinedstorage monitor <pos:block_pos> [action:word] [arg:word]",
        runtime::MUTATING_COMMAND_LEVEL,
    ));
    // The network's buffer, filled through the capability an FE cable uses.
    // Upstream's controller is filled by its neighbours; the harness has no FE
    // generator, so this command is the source, as `/refinedstorage info` is
    // the screen (a recorded harness/behaviour addition). It writes a buffer,
    // so it is an operator command (slice 13): the level is declared here and
    // re-checked in the body (`runtime::may_write_energy`).
    event.commands.push(Command::op(
        "refinedstorage energy <pos:block_pos> <amount:integer>",
        runtime::ENERGY_LEVEL,
    ));
    // The wireless grid's own buffer, read back from the item's component, and
    // filled through the item's energy capability the way an FE charger would
    // (upstream's grid item is an `ItemEnergyStorage`; the harness has no
    // charger at this pin). Two recorded harness/behaviour additions, twins of
    // `/refinedstorage energy` for the network's buffer — and the same operator
    // gate, because it writes the item's buffer.
    event.commands.push(Command::new("refinedstorage grid"));
    // The grid block's sort order, page, view type, autocraftable filter and
    // redstone mode (upstream's sorting-type/direction side buttons, scrollbar
    // and redstone-mode side button, which the pin's mod screen has no widget
    // for). Split by form like the drive's: the bare readout mutates nothing
    // and stays level 0; the form that writes the setting is an operator usage,
    // re-checked in the body.
    event
        .commands
        .push(Command::new("refinedstorage grid <pos:block_pos>"));
    event.commands.push(Command::op(
        "refinedstorage grid <pos:block_pos> <setting:word> [value:word] [value2:word]",
        runtime::MUTATING_COMMAND_LEVEL,
    ));
    event.commands.push(Command::op(
        "refinedstorage charge <amount:integer>",
        runtime::ENERGY_LEVEL,
    ));
    // The pattern grid's type: upstream switches it with a GUI button
    // (`PatternTypeButton`) the pin cannot draw, so a command reads and
    // writes it, like `/refinedstorage relay`. Split by form: the readout
    // mutates nothing and stays level 0; the form that writes the block
    // property is an operator usage, re-checked in the body.
    event
        .commands
        .push(Command::new("refinedstorage pattern <pos:block_pos>"));
    event.commands.push(Command::op(
        "refinedstorage pattern <pos:block_pos> [type:word]",
        runtime::MUTATING_COMMAND_LEVEL,
    ));
    // The storage block's configuration (upstream's storage screen side
    // buttons: access mode, void excess, insert/extract priority, fuzzy mode).
    // The pin draws no such screen, so a command reads and writes the same
    // fields, like `/refinedstorage relay`. Split by form: the bare readout
    // mutates nothing and stays level 0; the form that writes the block
    // entity's saved data is an operator usage, re-checked in the body.
    event
        .commands
        .push(Command::new("refinedstorage storage <pos:block_pos>"));
    event.commands.push(Command::op(
        "refinedstorage storage <pos:block_pos> <setting:word> [value:word] [value2:word]",
        runtime::MUTATING_COMMAND_LEVEL,
    ));
    // The disk drive's configuration (upstream's drive screen side buttons:
    // access mode, void excess, insert/extract priority, redstone mode, filter
    // mode, fuzzy mode; the filter entries are the same saved filter the
    // storage block reads). The pin draws no such screen, so a command reads
    // and writes the fields, like `/refinedstorage storage`. Split by form: the
    // bare readout stays level 0, the writing form is an operator usage
    // re-checked in the body.
    event
        .commands
        .push(Command::new("refinedstorage drive <pos:block_pos>"));
    event.commands.push(Command::op(
        "refinedstorage drive <pos:block_pos> <setting:word> [value:word] [value2:text]",
        runtime::MUTATING_COMMAND_LEVEL,
    ));
}

/// The `/refinedstorage` commands' bodies (`run_mod_command`).
pub(crate) fn on_run_mod_command(
    host: &mut dyn ServerHost,
    event: &mut RunModCommandEvent<'_>,
) -> Flow {
    let [root, sub] = event.command.literals.as_slice() else {
        return Flow::Continue;
    };
    if root != "refinedstorage" {
        return Flow::Continue;
    }
    if sub == "bound" {
        bound(host, event.source);
        return Flow::Cancel;
    }
    if sub == "grid" {
        let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
            grid_buffer(host, event.source);
            return Flow::Cancel;
        };
        let setting = match event.command.argument("setting") {
            Some(CommandArgumentValue::String(setting)) => Some(setting.clone()),
            _ => None,
        };
        let Some(setting) = setting else {
            grid_readout(host, *pos);
            return Flow::Cancel;
        };
        // Writing a grid setting changes a grid from any coordinates the caller
        // names, so it is an operator action (declared on the usage and asked
        // again here), like the grid search.
        if !runtime::may_mutate_network(event.source.permission().level()) {
            feedback(
                host,
                "Only an operator may set a grid's settings (permission level 2).",
            );
            return Flow::Cancel;
        }
        let value = match event.command.argument("value") {
            Some(CommandArgumentValue::String(value)) => value.clone(),
            _ => String::new(),
        };
        let value2 = match event.command.argument("value2") {
            Some(CommandArgumentValue::String(value)) => Some(value.clone()),
            _ => None,
        };
        grid_setting_cmd(host, *pos, &setting, &value, value2.as_deref());
        return Flow::Cancel;
    }
    if sub == "monitor" {
        let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
            feedback(
                host,
                "Usage: /refinedstorage monitor <x> <y> <z> [insert <count>|extract [one]]",
            );
            return Flow::Cancel;
        };
        // A `word` arrives as `String` exactly as a `text` did (`command/mod.rs`):
        // the dispatcher validated and delivered the tokens; the pure rule names
        // the action and refuses an unknown one.
        let action = match event.command.argument("action") {
            Some(CommandArgumentValue::String(s)) => s.as_str(),
            _ => "",
        };
        let arg = match event.command.argument("arg") {
            Some(CommandArgumentValue::String(s)) => s.as_str(),
            _ => "",
        };
        let Some(action) = parse_monitor_action(action, arg) else {
            feedback(
                host,
                "Usage: /refinedstorage monitor <x> <y> <z> [insert <count>|extract [one]]",
            );
            return Flow::Cancel;
        };
        // Insert and extract move a network's items from any coordinates
        // the caller names, so they are operator actions (review fix):
        // declared on the usage (`Command::op`) and asked again here, so
        // the gate does not rest on the dispatcher alone. The bare
        // readout mutates nothing and stays open to every player.
        if action != MonitorAction::Readout
            && !runtime::may_mutate_network(event.source.permission().level())
        {
            feedback(
                host,
                "Only an operator may insert or extract through a storage monitor (permission level 2).",
            );
            return Flow::Cancel;
        }
        monitor_cmd(host, event.source, *pos, action);
        return Flow::Cancel;
    }
    if sub == "relay" {
        let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
            feedback(host, "Usage: /refinedstorage relay <x> <y> <z> [on|off]");
            return Flow::Cancel;
        };
        let state = match event.command.argument("state") {
            Some(CommandArgumentValue::String(s)) if s.eq_ignore_ascii_case("off") => Some(false),
            Some(CommandArgumentValue::String(s)) if s.eq_ignore_ascii_case("on") => Some(true),
            _ => None,
        };
        // A toggle writes the relay's block property from any coordinates
        // the caller names, so it is an operator action (review fix):
        // declared on the usage (`Command::op`) and asked again here. The
        // bare readout mutates nothing and stays open to every player.
        if state.is_some() && !runtime::may_mutate_network(event.source.permission().level()) {
            feedback(
                host,
                "Only an operator may change a relay (permission level 2).",
            );
            return Flow::Cancel;
        }
        relay_config(host, *pos, state);
        return Flow::Cancel;
    }
    if sub == "pattern" {
        let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
            feedback(
                host,
                "Usage: /refinedstorage pattern <x> <y> <z> [crafting|processing]",
            );
            return Flow::Cancel;
        };
        match event.command.argument("type") {
            Some(CommandArgumentValue::String(text)) => {
                let text = text.clone();
                // The write form changes a block property from any
                // coordinates, so it is an operator action: declared on the
                // usage (`Command::op`) and asked again here.
                if !runtime::may_mutate_network(event.source.permission().level()) {
                    feedback(
                        host,
                        "Only an operator may change a pattern grid's type (permission level 2).",
                    );
                    return Flow::Cancel;
                }
                let Some(pattern) = runtime::PatternType::from_name(&text) else {
                    feedback(
                        host,
                        &format!("Unknown pattern type {text}: use crafting or processing."),
                    );
                    return Flow::Cancel;
                };
                pattern_config(host, *pos, Some(pattern));
            }
            _ => pattern_config(host, *pos, None),
        }
        return Flow::Cancel;
    }
    if sub == "storage" {
        let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
            feedback(
                host,
                "Usage: /refinedstorage storage <x> <y> <z> [access|void|priority|redstone|fuzzy <value>]",
            );
            return Flow::Cancel;
        };
        let setting = match event.command.argument("setting") {
            Some(CommandArgumentValue::String(setting)) => Some(setting.clone()),
            _ => None,
        };
        let Some(setting) = setting else {
            storage_readout(host, *pos);
            return Flow::Cancel;
        };
        // Writing the configuration changes a block from any coordinates the
        // caller names, so it is an operator action (declared on the usage and
        // asked again here), like the relay toggle.
        if !runtime::may_mutate_network(event.source.permission().level()) {
            feedback(
                host,
                "Only an operator may configure a storage block (permission level 2).",
            );
            return Flow::Cancel;
        }
        let value = match event.command.argument("value") {
            Some(CommandArgumentValue::String(value)) => value.clone(),
            _ => String::new(),
        };
        let value2 = match event.command.argument("value2") {
            Some(CommandArgumentValue::String(value)) => Some(value.clone()),
            _ => None,
        };
        storage_config_cmd(host, *pos, &setting, &value, value2.as_deref());
        return Flow::Cancel;
    }
    if sub == "drive" {
        let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
            feedback(
                host,
                "Usage: /refinedstorage drive <x> <y> <z> \
                 [access|void|priority|redstone|filter|fuzzy <value>] \
                 (filter add|remove <resource>, filter clear)",
            );
            return Flow::Cancel;
        };
        let setting = match event.command.argument("setting") {
            Some(CommandArgumentValue::String(setting)) => Some(setting.clone()),
            _ => None,
        };
        let Some(setting) = setting else {
            drive_readout(host, *pos);
            return Flow::Cancel;
        };
        // Writing the drive's configuration changes a block from any
        // coordinates the caller names, so it is an operator action (declared
        // on the usage and asked again here), like the storage block's.
        if !runtime::may_mutate_network(event.source.permission().level()) {
            feedback(
                host,
                "Only an operator may configure a disk drive (permission level 2).",
            );
            return Flow::Cancel;
        }
        let value = match event.command.argument("value") {
            Some(CommandArgumentValue::String(value)) => value.clone(),
            _ => String::new(),
        };
        let value2 = match event.command.argument("value2") {
            Some(CommandArgumentValue::String(value)) => Some(value.clone()),
            _ => None,
        };
        drive_config_cmd(host, *pos, &setting, &value, value2.as_deref());
        return Flow::Cancel;
    }
    if sub == "charge" {
        // Both energy writes are operator actions: declared on the command
        // (`Command::op`) and asked again here, so neither the gate nor its
        // refusal rests on the dispatcher alone.
        if !runtime::may_write_energy(event.source.permission().level()) {
            feedback(
                host,
                "Only an operator may charge a wireless grid (permission level 2).",
            );
            return Flow::Cancel;
        }
        let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount") else {
            feedback(host, "Usage: /refinedstorage charge <amount>");
            return Flow::Cancel;
        };
        charge_grid(host, event.source, u32::try_from(*amount).unwrap_or(0));
        return Flow::Cancel;
    }
    if sub == "energy" {
        if !runtime::may_write_energy(event.source.permission().level()) {
            feedback(
                host,
                "Only an operator may charge a network (permission level 2).",
            );
            return Flow::Cancel;
        }
        let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
            feedback(host, "Usage: /refinedstorage energy <x> <y> <z> <amount>");
            return Flow::Cancel;
        };
        let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount") else {
            feedback(host, "Usage: /refinedstorage energy <x> <y> <z> <amount>");
            return Flow::Cancel;
        };
        charge(host, *pos, u32::try_from(*amount).unwrap_or(0));
        return Flow::Cancel;
    }
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        feedback(
            host,
            "Usage: /refinedstorage <info|filter|wireless> <x> <y> <z> [text|dimension]",
        );
        return Flow::Cancel;
    };
    let pos = *pos;
    match sub.as_str() {
        "info" => {
            info(host, pos);
            Flow::Cancel
        }
        "filter" => {
            // Setting or clearing a grid's search is a write to that
            // grid's view, so it is an operator action (review fix):
            // declared on the usage (`Command::op`) and asked again here.
            if !runtime::may_mutate_network(event.source.permission().level()) {
                feedback(
                    host,
                    "Only an operator may set a grid search (permission level 2).",
                );
                return Flow::Cancel;
            }
            let filter = match event.command.argument("text") {
                Some(CommandArgumentValue::String(text)) => text.clone(),
                _ => String::new(),
            };
            filter_at(host, pos, &filter);
            Flow::Cancel
        }
        "wireless" => {
            let Some(CommandArgumentValue::Dimension(level)) =
                event.command.argument("dimension").cloned()
            else {
                feedback(
                    host,
                    "Usage: /refinedstorage wireless <x> <y> <z> <dimension>",
                );
                return Flow::Cancel;
            };
            wireless(host, event.source, event.command, pos, level);
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

fn feedback(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

/// The body of `/refinedstorage bound`: the transmitter the acting player's
/// wireless grid is bound to, read back from the item's own component.
fn bound(host: &mut dyn ServerHost, source: &CommandSource) {
    let player = match source {
        CommandSource::Player { player, .. } => player,
        _ => {
            feedback(host, "Only a player holds a wireless grid.");
            return;
        }
    };
    let held = ItemPlace::PlayerHand {
        player: player.uuid(),
        hand: Hand::Main,
    };
    let Some(stack) = held.stack(host) else {
        feedback(host, "No item in the main hand.");
        return;
    };
    if stack.item() != keys().wireless_grid {
        feedback(host, "The item in the main hand is not a wireless grid.");
        return;
    }
    match binding_of(&stack) {
        Some(binding) => feedback(
            host,
            &format!("Wireless grid bound to {}.", binding_name(&binding)),
        ),
        None => feedback(host, "The wireless grid is not bound."),
    }
}

/// The name a grid item reads as in the commands, none for a non-grid item:
/// the wireless grid and the portable grid share one `refinedstorage:energy`
/// component and one item energy capability shape.
fn grid_item_name(item: ItemKey) -> Option<&'static str> {
    let keys = keys();
    if item == keys.wireless_grid {
        Some("Wireless grid")
    } else if item == keys.portable_grid_item {
        Some("Portable grid")
    } else {
        None
    }
}

/// The body of `/refinedstorage grid`: the held grid's own buffer,
/// read from the item's `refinedstorage:energy` component through the same
/// capability a charge goes through, with the server tick the reading was taken
/// at (so a fall can be checked against ticks, not a wall clock).
fn grid_buffer(host: &mut dyn ServerHost, source: &CommandSource) {
    let Some(uuid) = player_of(host, source, "Only a player holds a wireless grid.") else {
        return;
    };
    let place = ItemPlace::PlayerHand {
        player: uuid,
        hand: Hand::Main,
    };
    let Some(stack) = place.stack(host) else {
        feedback(host, "No item in the main hand.");
        return;
    };
    let Some(name) = grid_item_name(stack.item()) else {
        feedback(host, "The item in the main hand is not a grid.");
        return;
    };
    let Some((stored, capacity)) = grid_energy(host, uuid, Hand::Main) else {
        feedback(host, &format!("The {name} has no energy buffer."));
        return;
    };
    let ticks = with_core(|core| core.ticks);
    feedback(
        host,
        &format!("{name} energy: {stored}/{capacity} FE, t={ticks}"),
    );
}

/// The body of `/refinedstorage charge <amount>`: bring the held wireless
/// grid's own buffer to `amount` FE through the item energy capability — an
/// insert the way a charger fills it, an extract the way a use drains it.
///
/// The held item must **be** the wireless grid before anything is written
/// (slice 13): a charge asked of another item answers so instead of filling
/// whatever buffer another mod's item happens to answer with.
fn charge_grid(host: &mut dyn ServerHost, source: &CommandSource, amount: u32) {
    let Some(uuid) = player_of(host, source, "Only a player holds a wireless grid.") else {
        return;
    };
    let place = ItemPlace::PlayerHand {
        player: uuid,
        hand: Hand::Main,
    };
    let Some(stack) = place.stack(host) else {
        feedback(host, "No item in the main hand.");
        return;
    };
    let Some(name) = grid_item_name(stack.item()) else {
        feedback(host, "The item in the main hand is not a grid.");
        return;
    };
    let Some(handler) = place.capability(host, &ITEM_ENERGY) else {
        feedback(host, &format!("The {name} has no energy buffer."));
        return;
    };
    let before = handler.amount(host);
    let capacity = handler.capacity(host);
    let target = amount.min(capacity);
    let insert = target.saturating_sub(before);
    let extract = before.saturating_sub(target);
    let _ = host
        .transaction(|host, tx| {
            let put = if insert > 0 {
                handler.insert(host, tx, insert)
            } else {
                0
            };
            let got = if extract > 0 {
                handler.extract(host, tx, extract)
            } else {
                0
            };
            Ok::<(u32, u32), mod_api::PlayerDataRefusal>((put, got))
        })
        .unwrap_or((0, 0));
    let after = handler.amount(host);
    feedback(
        host,
        &format!("{name} energy: {after}/{capacity} FE (was {before})"),
    );
}

/// The acting player a command's body needs, or a feedback line saying why it
/// has none.
fn player_of(host: &mut dyn ServerHost, source: &CommandSource, why_not: &str) -> Option<u128> {
    match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => {
            feedback(host, why_not);
            None
        }
    }
}

/// `/refinedstorage relay <pos> [on|off]`: read or set the storage pass-through
/// on a relay block (a harness/behaviour addition, the command form of the
/// GUI's "Pass storage" side button).
fn relay_config(host: &mut dyn ServerHost, pos: [i32; 3], set: Option<bool>) {
    if kind_at(host, pos) != Some(Kind::Relay) {
        feedback(host, "No relay there.");
        return;
    }
    if let Some(on) = set {
        host.set_block_property(
            pos,
            RELAY_STORAGE_PROPERTY,
            if on { "true" } else { "false" },
        );
    }
    let level = host.level(host.dimension());
    let on = level.is_some_and(|level| relay_storage_on(host, level, pos));
    let facing = level
        .and_then(|level| facing_in(host, level, pos))
        .map_or_else(|| "none".to_owned(), |face| face.property().to_owned());
    feedback(
        host,
        &format!(
            "Relay at {},{},{}: facing {}, storage pass-through {}",
            pos[0],
            pos[1],
            pos[2],
            facing,
            if on { "on" } else { "off" }
        ),
    );
}

/// The storage block's configuration: read it back, and write one setting when
/// `setting` is given (upstream's storage screen side buttons; the pin draws no
/// such screen, so this command is the route, like `/refinedstorage relay`).
/// `access` takes insert_extract/insert/extract, `void` and `fuzzy` on/off,
/// `priority` one or two ints (insert, and extract when given).
fn storage_config_cmd(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    setting: &str,
    value: &str,
    value2: Option<&str>,
) {
    if kind_at(host, pos) != Some(Kind::StorageBlock) {
        feedback(host, "No storage block there.");
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let mut payload = Compound::new();
    match setting.to_ascii_lowercase().as_str() {
        "access" => {
            let Some(access) = runtime::AccessMode::from_name(value) else {
                feedback(
                    host,
                    &format!("Unknown access mode {value}: use insert_extract, insert or extract."),
                );
                return;
            };
            payload.insert(STORAGE_ACCESS_KEY.into(), Tag::Int(access.saved()));
        }
        "void" => {
            let Some(void_excess) = on_off(value) else {
                feedback(
                    host,
                    &format!("Unknown value {value} for void: use on or off."),
                );
                return;
            };
            payload.insert(
                STORAGE_VOID_EXCESS_KEY.into(),
                Tag::Byte(i8::from(void_excess)),
            );
        }
        "fuzzy" => {
            let Some(fuzzy) = on_off(value) else {
                feedback(
                    host,
                    &format!("Unknown value {value} for fuzzy: use on or off."),
                );
                return;
            };
            payload.insert(STORAGE_FUZZY_KEY.into(), Tag::Byte(i8::from(fuzzy)));
        }
        "priority" => {
            let Ok(insert_priority) = value.parse::<i32>() else {
                feedback(
                    host,
                    &format!("Unknown insert priority {value}: use an integer."),
                );
                return;
            };
            payload.insert(
                STORAGE_INSERT_PRIORITY_KEY.into(),
                Tag::Int(insert_priority),
            );
            if let Some(second) = value2 {
                let Ok(extract_priority) = second.parse::<i32>() else {
                    feedback(
                        host,
                        &format!("Unknown extract priority {second}: use an integer."),
                    );
                    return;
                };
                payload.insert(
                    STORAGE_EXTRACT_PRIORITY_KEY.into(),
                    Tag::Int(extract_priority),
                );
            }
        }
        "redstone" => {
            let config = storage_block_config_at(&*host, level, pos);
            match config.with_redstone(value) {
                Ok(config) => {
                    payload.insert(REDSTONE_MODE_KEY.into(), Tag::Int(config.redstone.saved()));
                }
                Err(message) => {
                    feedback(host, &message);
                    return;
                }
            }
        }
        other => {
            feedback(
                host,
                &format!(
                    "Unknown storage setting {other}: use access, void, priority, \
                     redstone or fuzzy."
                ),
            );
            return;
        }
    }
    let Some(entity) = host.block_entity(level, pos) else {
        feedback(host, "No storage block entity there.");
        return;
    };
    if entity.merge_data(host, payload).is_err() {
        feedback(host, "The storage block refused the configuration write.");
        return;
    }
    storage_readout(host, pos);
}

/// The storage block's configuration line: the parsed reply of
/// `/refinedstorage storage <pos>` and the tail of its info line.
fn storage_readout(host: &mut dyn ServerHost, pos: [i32; 3]) {
    if kind_at(host, pos) != Some(Kind::StorageBlock) {
        feedback(host, "No storage block there.");
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let config = storage_block_config_at(&*host, level, pos);
    feedback(
        host,
        &format!(
            "Storage block at {},{},{}: {}",
            pos[0],
            pos[1],
            pos[2],
            storage_block_config_text(&config)
        ),
    );
}

/// A command's on/off (or true/false) word.
fn on_off(text: &str) -> Option<bool> {
    if text.eq_ignore_ascii_case("on") || text.eq_ignore_ascii_case("true") {
        Some(true)
    } else if text.eq_ignore_ascii_case("off") || text.eq_ignore_ascii_case("false") {
        Some(false)
    } else {
        None
    }
}

/// The disk drive's configuration: read it back, and write one setting when
/// `setting` is given (upstream's drive screen side buttons; the pin draws no
/// such screen, so this command is the route, like `/refinedstorage storage`).
/// `access` takes insert_extract/insert/extract; `void` and `fuzzy` on/off;
/// `priority` one or two ints (insert, and extract when given); `filter` the
/// filter's mode (allow or block) or an entry action (`add`/`remove` with the
/// resource, `clear`).
fn drive_config_cmd(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    setting: &str,
    value: &str,
    second: Option<&str>,
) {
    if kind_at(host, pos) != Some(Kind::DiskDrive) {
        feedback(host, "No disk drive there.");
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let config = drive_config_at(&*host, level, pos);
    let config = match config.with_setting(setting, value, second) {
        Ok(config) => config,
        Err(message) => {
            feedback(host, &message);
            return;
        }
    };
    let Some(entity) = host.block_entity(level, pos) else {
        feedback(host, "No disk drive entity there.");
        return;
    };
    if entity.merge_data(host, drive_config_data(&config)).is_err() {
        feedback(host, "The disk drive refused the configuration write.");
        return;
    }
    drive_readout(host, pos);
}

/// The saved payload of a drive's configuration write: upstream's own keys
/// (`am`/`ve`/`pri`/`epri`/`fm`/`rm`), this port's filter mode word and the
/// filter entries (the same saved filter the storage block reads, written in
/// the block's data).
fn drive_config_data(config: &runtime::DriveConfig) -> Compound {
    let mut payload = Compound::new();
    payload.insert(
        STORAGE_ACCESS_KEY.into(),
        Tag::Int(config.config.access.saved()),
    );
    payload.insert(
        STORAGE_VOID_EXCESS_KEY.into(),
        Tag::Byte(i8::from(config.config.void_excess)),
    );
    payload.insert(
        STORAGE_INSERT_PRIORITY_KEY.into(),
        Tag::Int(config.config.insert_priority),
    );
    payload.insert(
        STORAGE_EXTRACT_PRIORITY_KEY.into(),
        Tag::Int(config.config.extract_priority),
    );
    payload.insert(
        STORAGE_FUZZY_KEY.into(),
        Tag::Byte(i8::from(config.config.fuzzy)),
    );
    payload.insert(
        STORAGE_FILTER_MODE_KEY.into(),
        Tag::String(config.filter.mode().as_str().into()),
    );
    payload.insert(
        STORAGE_FILTER_KEY.into(),
        Tag::List(
            config
                .filter
                .entries()
                .iter()
                .map(|entry| Tag::String(entry.as_str().into()))
                .collect(),
        ),
    );
    payload.insert(REDSTONE_MODE_KEY.into(), Tag::Int(config.redstone.saved()));
    payload
}

/// The disk drive's configuration line: the parsed reply of
/// `/refinedstorage drive <pos>`.
fn drive_readout(host: &mut dyn ServerHost, pos: [i32; 3]) {
    if kind_at(host, pos) != Some(Kind::DiskDrive) {
        feedback(host, "No disk drive there.");
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let config = drive_config_at(&*host, level, pos);
    feedback(
        host,
        &format!(
            "Disk drive at {},{},{}: {}",
            pos[0],
            pos[1],
            pos[2],
            drive_config_text(&config)
        ),
    );
}

/// The pattern grid's type: read it back, and write it when `set` is some
/// (upstream's `PatternTypeButton`; the pin cannot draw a GUI button).
fn pattern_config(host: &mut dyn ServerHost, pos: [i32; 3], set: Option<runtime::PatternType>) {
    if kind_at(host, pos) != Some(Kind::PatternGrid) {
        feedback(host, "No pattern grid there.");
        return;
    }
    if let Some(pattern) = set {
        host.set_block_property(pos, PATTERN_TYPE_PROPERTY, pattern.as_str());
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let pattern = pattern_type(&*host, level, pos);
    let at = format!("{},{},{}", pos[0], pos[1], pos[2]);
    feedback(
        host,
        &format!("Pattern grid at {at}: type {}", pattern.as_str()),
    );
}

/// The storage monitor's parsed readout and its insert/extract, through
/// `/refinedstorage monitor <pos> [action] [arg]`. Upstream inserts by
/// right-clicking a held stack of the configured resource, extracts a full
/// stack (or one, sneaking) by left-clicking the front face, and configures the
/// displayed resource in a filter slot; the pin draws no such GUI, so the same
/// runtime rules are exercised by this command (the port's established harness
/// addition, like `/refinedstorage info` and `/refinedstorage relay`). The action
/// is the pure [`MonitorAction`] parsed by `runtime::parse_monitor_action`.
fn monitor_cmd(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pos: [i32; 3],
    action: MonitorAction,
) {
    if kind_at(host, pos) != Some(Kind::StorageMonitor) {
        feedback(host, "No storage monitor there.");
        return;
    }
    let state = with_core(|core| {
        core.monitor_state
            .get(&(host.dimension().to_owned(), pos))
            .cloned()
    });
    let Some(state) = state else {
        feedback(host, "Storage monitor: not yet read by a tick.");
        return;
    };
    let configured = (state.resource != "none").then_some(state.resource.as_str());
    match action {
        MonitorAction::Readout => info(host, pos),
        MonitorAction::Insert { count } => {
            let Some(uuid) = player_of(host, source, "Only a player holds items to insert.") else {
                return;
            };
            let place = ItemPlace::PlayerHand {
                player: uuid,
                hand: Hand::Main,
            };
            let Some(stack) = place.stack(host) else {
                feedback(host, "No item in the main hand.");
                return;
            };
            let id = resource_key(host, &stack);
            let count = count.min(stack.count());
            let Some(take) = monitor_insert(configured, &id, count) else {
                feedback(
                    host,
                    &format!("Storage monitor: refused {id}, not the configured resource."),
                );
                return;
            };
            let Some(level) = host.level(host.dimension()) else {
                return;
            };
            let net = network_at(host, pos);
            let storages = storages(host, level, &net);
            let mut disks = storages.disks();
            stamp(host, &mut disks);
            let dimension = host.dimension().to_owned();
            let moved = host
                .transaction(|host, tx| {
                    let moved = deposit_from(host, tx, &place, take, &mut disks);
                    storages.write_back(host, tx, level, &dimension, &disks);
                    Ok::<u32, mod_api::PlayerDataRefusal>(moved)
                })
                .unwrap_or(0);
            feedback(
                host,
                &format!(
                    "Storage monitor: inserted {moved} {id} (network now {}).",
                    {
                        let entries: Vec<(String, u32)> = disks
                            .iter()
                            .flat_map(|d| d.entries().iter())
                            .map(|e| (e.key(), e.count()))
                            .collect();
                        monitor_amount(entries.iter().map(|(k, c)| (k.as_str(), *c)), configured)
                    }
                ),
            );
        }
        MonitorAction::Extract { one } => {
            let Some(uuid) = player_of(host, source, "Only a player can receive an extraction.")
            else {
                return;
            };
            let Some(level) = host.level(host.dimension()) else {
                return;
            };
            let net = network_at(host, pos);
            let storages = storages(host, level, &net);
            let mut disks = storages.disks();
            stamp(host, &mut disks);
            let entries: Vec<(String, u32)> = disks
                .iter()
                .flat_map(|d| d.entries().iter())
                .map(|e| (e.key(), e.count()))
                .collect();
            let amount = monitor_amount(entries.iter().map(|(k, c)| (k.as_str(), *c)), configured);
            let key = entries
                .iter()
                .find(|(key, _)| {
                    configured.is_some_and(|c| {
                        key == c || key.strip_prefix(c).is_some_and(|r| r.starts_with('#'))
                    })
                })
                .map(|(key, _)| key.clone());
            let want = key
                .as_deref()
                .and_then(|k| monitor_extract(configured, k, amount as u32, !one))
                .unwrap_or(0);
            if want == 0 {
                feedback(
                    host,
                    "Storage monitor: nothing of the configured resource to extract.",
                );
                return;
            }
            let key_ref = key.as_deref().unwrap_or("");
            let dimension = host.dimension().to_owned();
            let moved = host
                .transaction(|host, tx| {
                    let got = withdraw_to_inventory(host, tx, &mut disks, key_ref, want, uuid);
                    storages.write_back(host, tx, level, &dimension, &disks);
                    Ok::<u32, mod_api::PlayerDataRefusal>(got)
                })
                .unwrap_or(0);
            feedback(
                host,
                &format!(
                    "Storage monitor: extracted {moved} {key_ref} (network now {}).",
                    {
                        let entries: Vec<(String, u32)> = disks
                            .iter()
                            .flat_map(|d| d.entries().iter())
                            .map(|e| (e.key(), e.count()))
                            .collect();
                        monitor_amount(entries.iter().map(|(k, c)| (k.as_str(), *c)), configured)
                    }
                ),
            );
        }
    }
}

/// The client renderer (slice 20): draw the configured resource as a floating
/// item on the monitor's front face, the shape upstream's
/// `StorageMonitorBlockEntityRenderer` draws. The configured id travels on the
/// block entity to the client; the pose starts at the block's corner, so the
/// item is centred, turned to the block's `facing` and set a little forward.
/// Kept geometry makes an idle monitor cost no per-frame call into the mod.
pub(crate) fn on_block_entity_submit(
    host: &dyn mod_api::ClientHost,
    event: &mut BlockEntitySubmitEvent<'_>,
) {
    use mod_api::HostBlockStates;
    if Kind::from_block(event.block) != Some(Kind::StorageMonitor) {
        return;
    }
    let Some(Tag::String(id)) = field(&event.entity.nbt, MONITOR_RESOURCE_KEY) else {
        return;
    };
    let id = id.to_string_lossy();
    let states = host.block_states();
    let active = event.state.property(&states, "active").ok().flatten() == Some("true");
    if !active || id == "none" {
        return;
    }
    let Some(key) = Identifier::parse(&id)
        .ok()
        .and_then(|id| host.item_key(&id))
    else {
        return;
    };
    let stack = ItemStack::of(key);
    let facing = event
        .state
        .property(&states, "facing")
        .ok()
        .flatten()
        .unwrap_or("north");
    let yaw = match facing {
        "east" => 90.0,
        "south" => 180.0,
        "west" => 270.0,
        _ => 0.0,
    };
    event.draw.push();
    event.draw.translate([0.5, 0.55, 0.5]);
    event
        .draw
        .rotate_about([0.0, 1.0, 0.0], yaw, [0.0, 0.0, 0.0]);
    event.draw.translate([0.0, 0.0, 0.45]);
    let _ = event
        .draw
        .item(&stack, mod_api::ItemDisplayContext::Fixed, None, 0);
    event.draw.pop();
    event.draw.keep();
}

/// `/refinedstorage info` on a portable grid: its disk, its items and its own
/// buffer - it is a standalone grid, so there is no network census to print.
fn portable_info(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let data = entity.data(&*host).unwrap_or_default();
    let disk = match field(&data, PORTABLE_DISK_KEY) {
        Some(Tag::Compound(disk)) if !disk.is_empty() => ItemStack::from_nbt(&*host, disk),
        _ => None,
    };
    let stored = level
        .capability(host, &ENERGY, pos, None)
        .map_or(0, |handler| handler.amount(host));
    let active = runtime::portable_active(disk.is_some(), stored);
    let (items, resources) = match &disk {
        Some(stack) => {
            let read = read_disk(&*host, stack);
            (read.total(), runtime::aggregate(&[read]).len())
        }
        None => (0, 0),
    };
    feedback(
        host,
        &format!(
            "Portable grid at {},{},{}: {} disk, {items} items in {resources} resources, energy {stored}/{} FE, {}",
            pos[0],
            pos[1],
            pos[2],
            if disk.is_some() { "1" } else { "0" },
            runtime::PORTABLE_GRID_CAPACITY,
            if active { "active" } else { "inactive" },
        ),
    );
}

fn info(host: &mut dyn ServerHost, pos: [i32; 3]) {
    if kind_at(host, pos) == Some(Kind::PortableGrid) {
        portable_info(host, pos);
        return;
    }
    if kind_at(host, pos).is_none() {
        feedback(host, "No Refined Storage network block there.");
        return;
    }
    let net = network_at(host, pos);
    let dimension = host.dimension().to_owned();
    let level = host.level(host.dimension());
    let drives: Vec<[i32; 3]> = net.of_kind(Kind::DiskDrive).collect();
    let (disks, items, resources) = {
        let keys: Vec<DiskKey> = drive_keys(&dimension, &drives);
        let mut all: Vec<Disk<Net>> = with_core(|core| {
            keys.iter()
                .filter_map(|key| core.disks.get(key).cloned())
                .collect()
        });
        let disks = all.len();
        // A relay's passed-through input network and an external storage are
        // network storage too: their stock counts in the totals, while `disks`
        // stays this network's own drive census.
        if let Some(level) = level {
            all.extend(
                live_relay(host, level, &net)
                    .into_iter()
                    .flat_map(|r| {
                        network_disks(&r.live, &r.external)
                            .into_iter()
                            .chain(r.blocks.into_iter().map(|block| block.disk))
                    })
                    .chain(external_disks(&live_external(host, level, &net)))
                    .chain(
                        live_blocks(host, level, &net, &dimension)
                            .into_iter()
                            .map(|block| block.disk),
                    ),
            );
        }
        let items: u64 = all.iter().map(Disk::total).sum();
        let resources = runtime::aggregate(&all).len();
        (disks, items, resources)
    };
    let online = net.online();
    // The buffer and what the network charges: the control readout a machine
    // menu would show as a bar, and the number the energy assertions compare.
    // `drawing` is what the always-on nodes take per tick (grid 10, drive 10 +
    // 4 a disk, transmitter 16 + 8 a range upgrade); `per work pass` is what the
    // two machines take once every `work_interval` ticks.
    let mut per_tick = 0;
    let mut per_pass = 0;
    if let Some(level) = level {
        for &(kind, at) in &net.nodes {
            let charge = charge_of(host, level, kind, at);
            match kind {
                Kind::Importer | Kind::Exporter => per_pass += charge,
                _ => per_tick += charge,
            }
        }
    }
    let stored = level.map_or(0, |level| stored_in(host, level, &net));
    let capacity = capacity_in(&net);
    let ticks = with_core(|core| core.ticks);
    let mut census = format!(
        "{} nodes, {} controller, {} drive, {} grid",
        net.nodes.len(),
        net.count(Kind::Controller),
        drives.len(),
        net.count(Kind::Grid),
    );
    for (kind, name) in [
        (Kind::WirelessTransmitter, "transmitter"),
        (Kind::Importer, "importer"),
        (Kind::Exporter, "exporter"),
        (Kind::ExternalStorage, "external storage"),
        (Kind::Interface, "interface"),
        (Kind::Relay, "relay"),
        (Kind::StorageBlock, "storage block"),
        (Kind::CraftingGrid, "crafting grid"),
        (Kind::PatternGrid, "pattern grid"),
    ] {
        let count = net.count(kind);
        if count > 0 {
            census.push_str(&format!(", {count} {name}"));
        }
    }
    feedback(
        host,
        &format!(
            "Refined Storage network at {},{},{}: {state} ({census}); {} disks, {items} items in {resources} resources; energy {stored}/{capacity} FE, drawing {per_tick}/tick{pass}, t={ticks}",
            pos[0],
            pos[1],
            pos[2],
            disks,
            state = if online { "online" } else { "offline" },
            pass = if per_pass > 0 {
                format!(" + {per_pass} per work pass")
            } else {
                String::new()
            },
        ),
    );
    if kind_at(host, pos) == Some(Kind::CraftingGrid) {
        crafting_info(host, pos);
    }
    if kind_at(host, pos) == Some(Kind::PatternGrid) {
        pattern_info(host, pos);
    }
    if kind_at(host, pos) == Some(Kind::WirelessTransmitter) {
        let range = host
            .level(host.dimension())
            .map_or(runtime::WIRELESS_RANGE, |level| range_at(host, level, pos));
        feedback(
            host,
            &format!(
                "Wireless transmitter at {},{},{}: range {}, {}",
                pos[0],
                pos[1],
                pos[2],
                runtime::range_label(range),
                if online { "active" } else { "inactive" },
            ),
        );
    }
    if kind_at(host, pos) == Some(Kind::DiskDrive) {
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let Some(entity) = host.block_entity(level, pos) else {
            return;
        };
        let mut found: Vec<String> = Vec::new();
        for slot in 0..DRIVE_SLOTS as u32 {
            let Some(item) = entity.item_slot(host, slot).ok().flatten() else {
                continue;
            };
            if !is_disk(&item) {
                continue;
            }
            let disk = read_disk(host, &item);
            found.push(format!(
                "slot {slot}: {} {}/{}",
                item.item().id(host),
                disk.total(),
                disk.capacity().label()
            ));
        }
        feedback(
            host,
            &format!(
                "Disk drive at {},{},{}: {} disk{}, {}{}",
                pos[0],
                pos[1],
                pos[2],
                found.len(),
                if found.len() == 1 { "" } else { "s" },
                if found.is_empty() {
                    "empty"
                } else {
                    "capacity "
                },
                found.join(", "),
            ),
        );
    }
    if kind_at(host, pos) == Some(Kind::StorageBlock) {
        let Some(level) = level else {
            return;
        };
        let Some(tier) = storage_tier_at(host, level, pos) else {
            return;
        };
        let stored = live_blocks(host, level, &net, host.dimension())
            .into_iter()
            .find(|block| block.pos == pos)
            .map_or(0, |block| block.disk.total());
        let capacity = storage_block_capacity_of(tier);
        // Finite tiers print their room as a number (the slice-17 readouts);
        // the creative tier has no room, so it prints `unlimited` — the value
        // the in-game assertion parses, as it does for the creative disk.
        let room = match capacity {
            DiskCapacity::Items(items) => items.to_string(),
            DiskCapacity::Unlimited => "unlimited".to_owned(),
        };
        let name = match tier {
            0 => "1k",
            1 => "4k",
            2 => "16k",
            3 => "64k",
            _ => "creative",
        };
        let filter = storage_filter_at(host, level, pos);
        let config = storage_block_config_at(&*host, level, pos);
        feedback(
            host,
            &format!(
                "Storage block at {},{},{}: {name}, {stored}/{room} items, {} FE/tick, filter {} [{}], {}",
                pos[0],
                pos[1],
                pos[2],
                runtime::storage_block_usage(tier),
                filter.mode().as_str(),
                filter.entries().join(", "),
                storage_block_config_text(&config),
            ),
        );
    }
    if kind_at(host, pos) == Some(Kind::ExternalStorage) {
        let Some(level) = level else {
            return;
        };
        let facing = facing_in(host, level, pos)
            .map_or_else(|| "none".to_owned(), |face| face.property().to_owned());
        let resources = live_external(host, level, &net)
            .first()
            .map_or(0, |storage| storage.disk.entries().len());
        feedback(
            host,
            &format!(
                "External storage at {},{},{}: facing {}, {} resources",
                pos[0], pos[1], pos[2], facing, resources
            ),
        );
    }
    if kind_at(host, pos) == Some(Kind::Detector) {
        let state = with_core(|core| core.detector_state.get(&(dimension.clone(), pos)).cloned());
        match state {
            Some(state) => {
                let mode = match state.mode {
                    DetectorMode::Under => "under",
                    DetectorMode::Equal => "equal",
                    DetectorMode::Above => "above",
                };
                feedback(
                    host,
                    &format!(
                        "Detector at {},{},{}: {} {} {}, network {}, {}, fuzzy {}, {} FE/tick",
                        pos[0],
                        pos[1],
                        pos[2],
                        state.resource,
                        state.threshold,
                        mode,
                        state.in_network,
                        if state.powered {
                            "powered"
                        } else {
                            "unpowered"
                        },
                        if state.fuzzy { "on" } else { "off" },
                        runtime::DETECTOR_USAGE,
                    ),
                );
            }
            None => feedback(host, "Detector: not yet read by a tick."),
        }
    }
    if kind_at(host, pos) == Some(Kind::StorageMonitor) {
        let state = with_core(|core| core.monitor_state.get(&(dimension.clone(), pos)).cloned());
        match state {
            Some(state) => feedback(
                host,
                &format!(
                    "Storage monitor at {},{},{}: {} {}, {}, {} FE/tick",
                    pos[0],
                    pos[1],
                    pos[2],
                    state.resource,
                    state.amount,
                    if state.active { "active" } else { "inactive" },
                    state.usage,
                ),
            ),
            None => feedback(host, "Storage monitor: not yet read by a tick."),
        }
    }
    if kind_at(host, pos) == Some(Kind::Interface) {
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let Some(entity) = host.block_entity(level, pos) else {
            return;
        };
        let filters: Vec<String> = (0..INTERFACE_FILTER_SLOTS as u32)
            .filter_map(|slot| entity.item_slot(host, slot).ok().flatten())
            .map(|stack| stack.item().id(host).to_owned())
            .collect();
        let exported: Vec<String> = (INTERFACE_FILTER_SLOTS as u32..INTERFACE_SLOTS as u32)
            .filter_map(|slot| entity.item_slot(host, slot).ok().flatten())
            .map(|stack| format!("{}:{}", stack.item().id(host), stack.count()))
            .collect();
        feedback(
            host,
            &format!(
                "Interface at {},{},{}: {} filter entries, {} exported [{}]",
                pos[0],
                pos[1],
                pos[2],
                filters.len(),
                exported.len(),
                exported.join(", ")
            ),
        );
    }
    if kind_at(host, pos) == Some(Kind::Relay) {
        let Some(level) = level else {
            return;
        };
        let facing = facing_in(host, level, pos)
            .map_or_else(|| "none".to_owned(), |face| face.property().to_owned());
        let passing = relay_storage_on(host, level, pos);
        let per_node = runtime::RELAY_INPUT_USAGE;
        let total = per_node + runtime::relay_output_usage(passing);
        feedback(
            host,
            &format!(
                "Relay at {},{},{}: facing {}, storage pass-through {}, {per_node} FE/tick per node ({total} FE/tick total)",
                pos[0],
                pos[1],
                pos[2],
                facing,
                if passing { "on" } else { "off" },
            ),
        );
    }
    if let Some(Kind::Importer | Kind::Exporter) = kind_at(host, pos) {
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let Some(entity) = host.block_entity(level, pos) else {
            return;
        };
        let items: Vec<Option<ItemStack>> = (0..MACHINE_SLOTS as u32)
            .map(|slot| entity.item_slot(host, slot).ok().flatten())
            .collect();
        let (speed, stacks, filter) = machine_slots(host, &items);
        let name = kind_at(host, pos)
            .and_then(Kind::machine_name)
            .unwrap_or("Machine");
        feedback(
            host,
            &runtime::machine_readout(name, pos, speed, stacks, filter.len()),
        );
    }
}

/// The body of `/refinedstorage wireless <pos> <dimension>`: the admission a
/// wireless grid asks of a transmitter before it answers the player's use —
/// the same dimension, an online network, and within the transmitter's range
/// (`NetworkItemPlayerValidator.isValid`).
fn wireless(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
    pos: [i32; 3],
    level: LevelRef,
) {
    if node_at(host, level, pos).first().map(|node| node.kind) != Some(Kind::WirelessTransmitter) {
        feedback(host, "No wireless transmitter there.");
        return;
    }
    let net = network_in(host, level, pos);
    let online = net.online();
    // The transmitter's own charge (16 FE plus 8 a range upgrade) against what
    // the network holds: upstream's `node.isActive()` step, before the range.
    let fit = fit_at(host, level, pos, TRANSMITTER_SLOTS);
    let charge = runtime::usage(Kind::WirelessTransmitter, fit, 0);
    let energy = runtime::Energy::new(stored_in(host, level, &net), charge);
    // Upstream hands the validator the *player's* coordinates; the command's
    // own dimension is the dimension the use happens in (`execute in` moves it),
    // and a player's real position is used for the distance so a rewritten
    // execution position cannot fake a range pass.
    let from = match source {
        CommandSource::Player { player, .. } => player.entity().position(host),
        _ => Some(command.position),
    };
    let Some(from) = from else {
        feedback(host, "No position for this use.");
        return;
    };
    let distance = runtime::distance(from, pos);
    let range = range_at(host, level, pos);
    match runtime::admit(
        online,
        command.dimension == level.dimension(),
        energy,
        distance,
        range,
    ) {
        Ok(()) => feedback(
            host,
            &format!(
                "Wireless access at {},{},{}: accepted ({distance:.1} of {}, {} network)",
                pos[0],
                pos[1],
                pos[2],
                runtime::range_label(range),
                if online { "online" } else { "offline" },
            ),
        ),
        Err(refusal) => feedback(
            host,
            &format!(
                "Wireless access at {},{},{}: refused ({refusal})",
                pos[0], pos[1], pos[2]
            ),
        ),
    }
}

fn filter_at(host: &mut dyn ServerHost, pos: [i32; 3], filter: &str) {
    if kind_at(host, pos) != Some(Kind::Grid) {
        feedback(host, "No grid there.");
        return;
    }
    let dimension = host.dimension().to_owned();
    with_core(|core| {
        core.filters
            .retain(|(dim, at), _| !(dim == &dimension && *at == pos));
        if !filter.is_empty() {
            core.filters.insert((dimension, pos), filter.to_owned());
        }
    });
    if filter.is_empty() {
        feedback(host, "Grid search cleared.");
    } else {
        feedback(host, &format!("Grid search: {filter}"));
    }
}

/// The grid's sort order, page, view type, autocraftable filter and redstone
/// mode: the parsed reply of `/refinedstorage grid <pos>`.
fn grid_readout(host: &mut dyn ServerHost, pos: [i32; 3]) {
    if kind_at(host, pos) != Some(Kind::Grid) {
        feedback(host, "No grid there.");
        return;
    }
    let dimension = host.dimension().to_owned();
    let (order, page, total, grid) = with_core(|core| {
        let key = (dimension.clone(), pos);
        (
            core.sorts.get(&key).copied().unwrap_or_default(),
            core.pages.get(&key).copied().unwrap_or_default(),
            core.page_totals.get(&key).copied().unwrap_or(0),
            core.views.get(&key).copied().unwrap_or_default(),
        )
    });
    let redstone = host
        .level(host.dimension())
        .map(|level| grid_config_at(&*host, level, pos).redstone)
        .unwrap_or_default();
    feedback(
        host,
        &format!(
            "Grid at {},{},{}: sort {}, page {}, {}, redstone {}",
            pos[0],
            pos[1],
            pos[2],
            order.label(),
            page.label(total, GRID_SLOTS),
            grid.label(),
            redstone.as_str()
        ),
    );
}

/// Why a `view` or `filter` write is refused, in the player's words.
fn view_refusal(error: runtime::ViewError) -> String {
    match error {
        runtime::ViewError::UnknownView(name) => {
            format!("Unknown view {name}: use all, storable or craftable.")
        }
        runtime::ViewError::UnknownFilter(name) => {
            format!("Unknown filter {name}: use autocraftable.")
        }
        runtime::ViewError::UnknownFilterValue(value) => {
            format!("Unknown filter value {value}: use on or off.")
        }
        runtime::ViewError::NoAutocraftingSystem => "The craftable view and the autocraftable filter need an autocrafting system (blocked(no-autocrafting-system)): this port has no pattern and no crafting queue.".to_owned(),
    }
}

/// `/refinedstorage grid <pos> sort <field> [direction]`, `<pos> page <n>`,
/// `<pos> view <all|storable|craftable>`, `<pos> redstone <ignore|high|low>` and
/// `<pos> filter [autocraftable] <on|off>`: write the grid's sort order, page,
/// view type, redstone mode or autocraftable filter. Upstream's sorting and
/// scrolling are side buttons, a scrollbar widget and a redstone-mode side
/// button the pin's mod screen cannot draw, so the command is the route, like
/// the drive's settings.
fn grid_setting_cmd(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    setting: &str,
    value: &str,
    second: Option<&str>,
) {
    if kind_at(host, pos) != Some(Kind::Grid) {
        feedback(host, "No grid there.");
        return;
    }
    if setting == "redstone" {
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let config = grid_config_at(&*host, level, pos);
        let config = match config.with_redstone(value) {
            Ok(config) => config,
            Err(message) => {
                feedback(host, &message);
                return;
            }
        };
        let Some(entity) = host.block_entity(level, pos) else {
            feedback(host, "No grid entity there.");
            return;
        };
        if entity.merge_data(host, grid_config_data(&config)).is_err() {
            feedback(host, "The grid refused the configuration write.");
            return;
        }
        grid_readout(host, pos);
        return;
    }
    if setting == "page" {
        if value.is_empty() {
            feedback(host, "Usage: /refinedstorage grid <pos> page <n>.");
            return;
        }
        let Ok(index) = value.parse::<usize>() else {
            feedback(host, &format!("Page {value} is not a number."));
            return;
        };
        let dimension = host.dimension().to_owned();
        let total = with_core(|core| {
            core.page_totals
                .get(&(dimension.clone(), pos))
                .copied()
                .unwrap_or(0)
        });
        let page = match runtime::Page::new(index).checked(total, GRID_SLOTS) {
            Ok(page) => page,
            Err(runtime::PageError::OutOfRange { page, pages }) => {
                let plural = if pages == 1 { "" } else { "s" };
                feedback(
                    host,
                    &format!("Page {page} is out of range: the grid has {pages} page{plural}."),
                );
                return;
            }
        };
        with_core(|core| core.pages.insert((dimension, pos), page));
        grid_readout(host, pos);
        return;
    }
    if setting == "sort" {
        let order = match runtime::SortOrder::parse(value, second) {
            Ok(order) => order,
            Err(runtime::SortError::UnknownField(name)) => {
                feedback(
                    host,
                    &format!("Unknown sort field {name}: use quantity, name, id or last_modified."),
                );
                return;
            }
            Err(runtime::SortError::UnknownDirection(name)) => {
                feedback(
                    host,
                    &format!("Unknown sort direction {name}: use asc or desc."),
                );
                return;
            }
        };
        let dimension = host.dimension().to_owned();
        with_core(|core| core.sorts.insert((dimension, pos), order));
        grid_readout(host, pos);
        return;
    }
    if setting == "view" {
        let view = match runtime::ViewType::from_name(value) {
            Ok(view) => view,
            Err(error) => {
                feedback(host, &view_refusal(error));
                return;
            }
        };
        let dimension = host.dimension().to_owned();
        with_core(|core| {
            core.views.entry((dimension, pos)).or_default().view = view;
        });
        grid_readout(host, pos);
        return;
    }
    if setting == "filter" {
        // `filter [autocraftable] <on|off>`: with two words the first is the
        // filter's name and the second its value; with one it is the value.
        let parsed = match second {
            Some(on_off) => runtime::AutocraftableFilter::parse(Some(value), on_off),
            None => runtime::AutocraftableFilter::parse(None, value),
        };
        let filter = match parsed {
            Ok(filter) => filter,
            Err(error) => {
                feedback(host, &view_refusal(error));
                return;
            }
        };
        let dimension = host.dimension().to_owned();
        with_core(|core| {
            core.views.entry((dimension, pos)).or_default().filter = filter;
        });
        grid_readout(host, pos);
        return;
    }
    feedback(
        host,
        &format!(
            "Unknown grid setting {setting}: use sort <quantity|name|id|last_modified> [asc|desc], page <n>, view <all|storable|craftable>, redstone <ignore|high|low> or filter [autocraftable] <on|off>."
        ),
    );
}

/// `/refinedstorage energy <pos> <amount>`: bring the network's buffer to
/// `amount` FE through the controller's declared energy capability — an insert
/// the way an FE cable fills it, an extract the way a consumer takes it. The
/// harness has no generator at this pin, so the command is the source; it
/// writes only what the game's own handler would.
fn charge(host: &mut dyn ServerHost, pos: [i32; 3], amount: u32) {
    let net = network_at(host, pos);
    if net.count(Kind::Controller) == 0 {
        feedback(host, "No controller on the network: nothing to charge.");
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let before = stored_in(host, level, &net);
    let capacity = capacity_in(&net);
    let target = amount.min(capacity);
    let mut insert = target.saturating_sub(before);
    let mut extract = before.saturating_sub(target);
    for at in net.of_kind(Kind::Controller) {
        if insert == 0 && extract == 0 {
            break;
        }
        let Some(handler) = level.capability(host, &ENERGY, at, None) else {
            continue;
        };
        let (put, got) = host
            .transaction(|host, tx| {
                let put = if insert > 0 {
                    handler.insert(host, tx, insert)
                } else {
                    0
                };
                let got = if extract > 0 {
                    handler.extract(host, tx, extract)
                } else {
                    0
                };
                Ok::<(u32, u32), mod_api::PlayerDataRefusal>((put, got))
            })
            .unwrap_or((0, 0));
        insert = insert.saturating_sub(put);
        extract = extract.saturating_sub(got);
    }
    let after = stored_in(host, level, &net);
    feedback(
        host,
        &format!(
            "Network energy at {},{},{}: {after}/{capacity} FE (was {before})",
            pos[0], pos[1], pos[2]
        ),
    );
}

#[cfg(test)]
mod tests {
    use super::{DiskCapacity, SavedDisk, StorageComponent, field};
    use mod_api::{Component, Compound, Tag};

    /// The disk component saves its times in a list parallel to the stacks and
    /// still reads every older shape (a compound with no times key; 0.2.10's
    /// bare stack list).
    #[test]
    fn a_disk_component_round_trips_its_times_and_reads_the_old_shapes() {
        let saved = SavedDisk {
            capacity: Some(DiskCapacity::Items(1024)),
            stacks: vec![Compound::new()],
            times: vec![7],
        };
        let tag = StorageComponent.encode(saved);
        let read = StorageComponent
            .decode(&tag)
            .expect("the component decodes");
        assert_eq!(read.times, vec![7], "the times travel beside the stacks");

        let mut old = Compound::new();
        old.insert("capacity".into(), Tag::Long(1024));
        old.insert(
            "stacks".into(),
            Tag::List(vec![Tag::Compound(Compound::new())]),
        );
        let read = StorageComponent
            .decode(&Tag::Compound(old))
            .expect("an old component decodes");
        assert!(read.times.is_empty(), "an old disk reads no times");

        let read = StorageComponent
            .decode(&Tag::List(vec![Tag::Compound(Compound::new())]))
            .expect("0.2.10's bare list decodes");
        assert!(read.times.is_empty());
        assert_eq!(read.capacity, None);
    }

    /// The saved grid view is read back through [`field`], the lookup that
    /// replaced the SDK's `JavaString` (and with it the second path dependency
    /// the launcher refused): a mark written with `KEY.into()` is found again,
    /// and its own keys are found in the nested compound.
    #[test]
    fn a_saved_view_mark_is_found_by_its_java_key() {
        let mut mark = Compound::new();
        mark.insert("owned".into(), Tag::Byte(1));
        mark.insert("item".into(), Tag::Compound(Compound::new()));
        let mut nbt = Compound::new();
        nbt.insert(
            "RefinedStorageView".into(),
            Tag::List(vec![Tag::Compound(mark)]),
        );

        let Some(Tag::List(marks)) = field(&nbt, "RefinedStorageView") else {
            panic!("the saved view was not found: {nbt:?}");
        };
        let Tag::Compound(mark) = &marks[0] else {
            panic!("the mark is not a compound: {marks:?}");
        };
        assert_eq!(field(mark, "owned"), Some(&Tag::Byte(1)), "the owned mark");
        assert!(
            matches!(field(mark, "item"), Some(Tag::Compound(item)) if item.is_empty()),
            "the item mark: {:?}",
            field(mark, "item")
        );
        assert_eq!(field(mark, "Owned"), None, "the lookup is case-sensitive");
        assert_eq!(field(&nbt, "StorageView"), None, "it is a whole-key match");
    }
}

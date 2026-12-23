// Refined Storage slice 1 for Horizon: the item network core's pure model.
//
// Ported from Refined Storage 2.0.9 (refinedmods/refinedstorage2, MIT); this is
// a clean-room rewrite from the mod's observed behaviour, its data files and
// its public documentation. Local-only until the maintainer approves
// publishing (ARCHITECTURE.md §8).
//
// This module is the standalone, unit-tested core: the network's connected
// component and its on/off rule, a storage disk's capacity and contents, the
// aggregated view a grid shows, and the reconciliation of the grid's menu
// slots against the network. Everything that needs the game (block entities,
// menus, item components, commands) lives in `support.rs` and is injected as
// `crate::game::refinedstorage_state`.

/// A 1k storage disk's capacity in items (upstream `ItemStorageVariant.ONE_K`).
pub const CAPACITY_1K: u64 = 1024;
/// A 4k storage disk's capacity in items (upstream `ItemStorageVariant.FOUR_K`).
pub const CAPACITY_4K: u64 = CAPACITY_1K * 4;
/// A 16k storage disk's capacity in items (upstream `ItemStorageVariant.SIXTEEN_K`).
pub const CAPACITY_16K: u64 = CAPACITY_1K * 4 * 4;
/// A 64k storage disk's capacity in items (upstream `ItemStorageVariant.SIXTY_FOUR_K`).
pub const CAPACITY_64K: u64 = CAPACITY_1K * 4 * 4 * 4;
/// The grid's menu shows a 9x6 grid of aggregated entries.
pub const GRID_SLOTS: usize = 54;
/// The disk drive's slots (upstream `AMOUNT_OF_DISKS` is 8; the pin's menu
/// types only show 9/18/27/45/54 slots, so the port shows one row of nine and
/// records the difference).
pub const DRIVE_SLOTS: usize = 9;
/// The most blocks one flood fill visits; a network larger than this is cut.
pub const NETWORK_CAP: usize = 512;
/// How far a wireless transmitter reaches, in blocks (upstream
/// `DefaultEnergyUsage.WIRELESS_TRANSMITTER_BASE_RANGE`, the config key
/// `wirelessTransmitter.baseRange`; this port carries no config file yet, so the
/// upstream default is the rule).
pub const WIRELESS_RANGE: u32 = 16;
/// How much range one range upgrade adds, in blocks (upstream
/// `DefaultEnergyUsage.RANGE_UPGRADE_RANGE`, the config key
/// `upgrade.rangeUpgradeRange`).
pub const RANGE_PER_UPGRADE: u32 = 8;
/// The most range upgrades a wireless transmitter takes: upstream registers the
/// range upgrade for `WIRELESS_TRANSMITTER` with `maxAmount` 4, and its
/// `UpgradeContainer` refuses a fifth.
pub const MAX_RANGE_UPGRADES: u32 = 4;
/// The range a creative range upgrade gives: upstream's
/// `CreativeRangeUpgradeWirelessTransmitterRangeModifier` answers
/// `Integer.MAX_VALUE`, which no finite distance exceeds.
pub const CREATIVE_RANGE: u32 = i32::MAX as u32;

/// The relay's input-network charge, in FE per tick (upstream
/// `DefaultEnergyUsage.RELAY_INPUT_NETWORK`). The input node pays it while its
/// network is online, whether or not anything is passed through.
pub const RELAY_INPUT_USAGE: u32 = 8;
/// The relay's output-network charge, in FE per tick (upstream
/// `DefaultEnergyUsage.RELAY_OUTPUT_NETWORK`). The output node pays it only
/// while at least one component is delegated — see [`relay_output_usage`].
pub const RELAY_OUTPUT_USAGE: u32 = 8;

/// The item-storage-block ids (upstream `Blocks.getItemStorageBlock` over
/// `ItemStorageVariant`'s tiers). A storage block holds its own storage, not a
/// storage disk (slice 17); the creative one has no ceiling (slice 18).
pub const STORAGE_BLOCK_IDS: [&str; 5] = [
    "refinedstorage:1k_storage_block",
    "refinedstorage:4k_storage_block",
    "refinedstorage:16k_storage_block",
    "refinedstorage:64k_storage_block",
    CREATIVE_STORAGE_BLOCK,
];

/// The creative storage block (upstream `ItemStorageVariant.CREATIVE`, whose
/// `@Nullable Long capacity` is `null`): creative-only, no recipe, no ceiling.
pub const CREATIVE_STORAGE_BLOCK: &str = "refinedstorage:creative_storage_block";

/// The dyed grid ids (slice 31): upstream registers one grid block per dye
/// (`Blocks.getGrid()` over the 16 `GridBlock`s, `#refinedstorage:grids`
/// naming every one), and they are all the same kind. `light_blue` is the base
/// `grid`'s own model, so its colour is the base id, not a separate block.
pub const DYED_GRIDS: [&str; 15] = [
    "refinedstorage:white_grid",
    "refinedstorage:orange_grid",
    "refinedstorage:magenta_grid",
    "refinedstorage:yellow_grid",
    "refinedstorage:lime_grid",
    "refinedstorage:pink_grid",
    "refinedstorage:gray_grid",
    "refinedstorage:light_gray_grid",
    "refinedstorage:cyan_grid",
    "refinedstorage:purple_grid",
    "refinedstorage:blue_grid",
    "refinedstorage:brown_grid",
    "refinedstorage:green_grid",
    "refinedstorage:red_grid",
    "refinedstorage:black_grid",
];

/// The dyed controller ids (slice 35): upstream registers one controller block
/// per dye (`AbstractControllerBlock` subclasses, `#refinedstorage:controllers`
/// naming all 16), and they are all the base controller's kind - one block
/// entity type, one energy buffer, one `energy_type` state. The base
/// `controller` is `light_blue`'s own model, so that colour is the base id, not
/// a separate block.
pub const DYED_CONTROLLERS: [&str; 15] = [
    "refinedstorage:white_controller",
    "refinedstorage:orange_controller",
    "refinedstorage:magenta_controller",
    "refinedstorage:yellow_controller",
    "refinedstorage:lime_controller",
    "refinedstorage:pink_controller",
    "refinedstorage:gray_controller",
    "refinedstorage:light_gray_controller",
    "refinedstorage:cyan_controller",
    "refinedstorage:purple_controller",
    "refinedstorage:blue_controller",
    "refinedstorage:brown_controller",
    "refinedstorage:green_controller",
    "refinedstorage:red_controller",
    "refinedstorage:black_controller",
];

/// The dyed cable ids with their dye (slice 34): upstream registers one
/// `CableBlock` per dye and `#refinedstorage:cables` names all 16. The base
/// `cable` is gray's own model, so there is no `gray_cable`; it is also the
/// **default** colour, which connects to every dye (upstream
/// `ColorableBlock::canAlwaysConnect` is true for the default), while two dyed
/// cables only join when their colours match.
pub const DYED_CABLES: [(&str, &str); 15] = [
    ("refinedstorage:white_cable", "white"),
    ("refinedstorage:orange_cable", "orange"),
    ("refinedstorage:magenta_cable", "magenta"),
    ("refinedstorage:light_blue_cable", "light_blue"),
    ("refinedstorage:yellow_cable", "yellow"),
    ("refinedstorage:lime_cable", "lime"),
    ("refinedstorage:pink_cable", "pink"),
    ("refinedstorage:light_gray_cable", "light_gray"),
    ("refinedstorage:cyan_cable", "cyan"),
    ("refinedstorage:purple_cable", "purple"),
    ("refinedstorage:blue_cable", "blue"),
    ("refinedstorage:brown_cable", "brown"),
    ("refinedstorage:green_cable", "green"),
    ("refinedstorage:red_cable", "red"),
    ("refinedstorage:black_cable", "black"),
];

/// The dye a dyed cable id is, or `None` for any other block (the base cable
/// included: it is the default colour).
pub fn cable_color(block: &str) -> Option<&'static str> {
    DYED_CABLES
        .into_iter()
        .find(|(id, _)| *id == block)
        .map(|(_, color)| color)
}

/// The dyed crafting grid ids (slice 32): upstream registers a
/// `CraftingGridBlock` per dye, and `#refinedstorage:crafting_grids` names all
/// 16 (the base `crafting_grid` is `light_blue`'s model). They are all the
/// crafting grid's kind: their matrices tick and their menus open.
pub const DYED_CRAFTING_GRIDS: [&str; 15] = [
    "refinedstorage:white_crafting_grid",
    "refinedstorage:orange_crafting_grid",
    "refinedstorage:magenta_crafting_grid",
    "refinedstorage:yellow_crafting_grid",
    "refinedstorage:lime_crafting_grid",
    "refinedstorage:pink_crafting_grid",
    "refinedstorage:gray_crafting_grid",
    "refinedstorage:light_gray_crafting_grid",
    "refinedstorage:cyan_crafting_grid",
    "refinedstorage:purple_crafting_grid",
    "refinedstorage:blue_crafting_grid",
    "refinedstorage:brown_crafting_grid",
    "refinedstorage:green_crafting_grid",
    "refinedstorage:red_crafting_grid",
    "refinedstorage:black_crafting_grid",
];

/// The dyed pattern grid ids (slice 32): the same 15 colours, the pattern
/// grid's kind (`#refinedstorage:pattern_grids` names all 16, the base being
/// `light_blue`'s model).
pub const DYED_PATTERN_GRIDS: [&str; 15] = [
    "refinedstorage:white_pattern_grid",
    "refinedstorage:orange_pattern_grid",
    "refinedstorage:magenta_pattern_grid",
    "refinedstorage:yellow_pattern_grid",
    "refinedstorage:lime_pattern_grid",
    "refinedstorage:pink_pattern_grid",
    "refinedstorage:gray_pattern_grid",
    "refinedstorage:light_gray_pattern_grid",
    "refinedstorage:cyan_pattern_grid",
    "refinedstorage:purple_pattern_grid",
    "refinedstorage:blue_pattern_grid",
    "refinedstorage:brown_pattern_grid",
    "refinedstorage:green_pattern_grid",
    "refinedstorage:red_pattern_grid",
    "refinedstorage:black_pattern_grid",
];

/// The detector block (upstream `common/detector/DetectorBlock`): a network node
/// that emits a redstone signal from a comparison of a configured resource's
/// network amount (slice 19).
pub const DETECTOR_ID: &str = "refinedstorage:detector";

/// The dyed detector ids (slice 36): upstream registers one detector block per
/// dye (`#refinedstorage:detectors` names all 16), and they are all the base
/// detector's kind - one block entity, one tick, one saved resource / amount /
/// mode configuration. The base `detector` is `light_blue`'s own model, so that
/// colour is the base id, not a separate block.
pub const DYED_DETECTORS: [&str; 15] = [
    "refinedstorage:white_detector",
    "refinedstorage:orange_detector",
    "refinedstorage:magenta_detector",
    "refinedstorage:yellow_detector",
    "refinedstorage:lime_detector",
    "refinedstorage:pink_detector",
    "refinedstorage:gray_detector",
    "refinedstorage:light_gray_detector",
    "refinedstorage:cyan_detector",
    "refinedstorage:purple_detector",
    "refinedstorage:blue_detector",
    "refinedstorage:brown_detector",
    "refinedstorage:green_detector",
    "refinedstorage:red_detector",
    "refinedstorage:black_detector",
];

/// The storage monitor block (upstream `common/storagemonitor/StorageMonitorBlock`):
/// a network node that displays a configured resource's network amount on its
/// front face (slice 20).
pub const STORAGE_MONITOR_ID: &str = "refinedstorage:storage_monitor";

/// The storage monitor's charge in FE per tick (upstream
/// `DefaultEnergyUsage.STORAGE_MONITOR`).
pub const STORAGE_MONITOR_USAGE: u32 = 4;

/// The amount a non-sneaking front-face extraction takes (upstream
/// `ItemStorageMonitorExtractionStrategy`: the resource's default max stack size).
pub const STORAGE_MONITOR_STACK: u32 = 64;

/// A storage block's capacity in items (upstream `ItemStorageVariant`, the same
/// numbers the disks of slices 2 and 11 use). The four finite tiers share the
/// disk capacities; the creative block is measured separately as `Unlimited`.
pub fn storage_block_capacity(block: &str) -> Option<u64> {
    if block == CREATIVE_STORAGE_BLOCK {
        // Upstream's null capacity: no ceiling. `DiskCapacity::room` uses
        // `u64::MAX` for the marker; the disk itself is built as `Unlimited`
        // by [`storage_block_disk_capacity`] so its readout says so.
        return Some(u64::MAX);
    }
    STORAGE_BLOCK_IDS
        .iter()
        .zip([
            CAPACITY_1K,
            CAPACITY_4K,
            CAPACITY_16K,
            CAPACITY_64K,
            u64::MAX,
        ])
        .find_map(|(id, capacity)| (block == *id).then_some(capacity))
}

/// A storage block's capacity as the disk model reads it: a finite room, or the
/// creative block's no-ceiling marker.
pub fn storage_block_disk_capacity(block: &str) -> Option<DiskCapacity> {
    if block == CREATIVE_STORAGE_BLOCK {
        return Some(DiskCapacity::Unlimited);
    }
    storage_block_capacity(block).map(DiskCapacity::Items)
}

/// A storage block's FE per tick by tier (upstream `DefaultEnergyUsage`:
/// ONE_K_STORAGE_BLOCK=2, FOUR_K=4, SIXTEEN_K=6, SIXTY_FOUR_K=8,
/// CREATIVE_STORAGE_BLOCK=16).
pub const STORAGE_BLOCK_USAGE: [u32; 5] = [2, 4, 6, 8, 16];

/// The charge of storage-block tier `tier` (0 = 1k … 3 = 64k, 4 = creative).
pub fn storage_block_usage(tier: usize) -> u32 {
    STORAGE_BLOCK_USAGE.get(tier).copied().unwrap_or(0)
}

/// The most entries a storage block's filter holds: upstream's filter container
/// is `ResourceContainerImpl.createForFilter`, nine slots.
pub const STORAGE_FILTER_ENTRIES: usize = 9;

/// How a storage block's filter reads its entries (upstream `FilterMode`):
/// [`Allow`](StorageFilterMode::Allow) stores only what the entries name,
/// [`Block`](StorageFilterMode::Block) stores everything else. Upstream
/// defaults to `Block` (`Filter.mode = FilterMode.BLOCK`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StorageFilterMode {
    /// Store only the named resources.
    Allow,
    /// Store everything but the named resources (upstream's default).
    #[default]
    Block,
}

impl StorageFilterMode {
    /// The saved spelling (this port's string; upstream saves an int under
    /// `fim`, `FilterModeSettings`).
    pub fn as_str(self) -> &'static str {
        match self {
            StorageFilterMode::Allow => "allow",
            StorageFilterMode::Block => "block",
        }
    }

    /// A saved name back into a mode; `None` for an unknown one (the caller keeps
    /// upstream's default).
    pub fn from_name(name: &str) -> Option<Self> {
        if name.eq_ignore_ascii_case("allow") {
            Some(StorageFilterMode::Allow)
        } else if name.eq_ignore_ascii_case("block") {
            Some(StorageFilterMode::Block)
        } else {
            None
        }
    }
}

/// A storage block's filter: the resource entries and the mode they are read
/// under (upstream's `Filter` + `FilterMode`, saved by `FilterWithFuzzyMode`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StorageFilter {
    entries: Vec<String>,
    mode: StorageFilterMode,
    /// Whether entries match by item id only (upstream's `FilterWithFuzzyMode`
    /// `fm` normalizer).
    fuzzy: bool,
}

impl StorageFilter {
    /// A filter reading `entries` under `mode`.
    pub fn new(entries: Vec<String>, mode: StorageFilterMode) -> Self {
        StorageFilter {
            entries,
            mode,
            fuzzy: false,
        }
    }

    /// The same filter with its fuzzy mode set: on, an entry names every
    /// damage value and component of its item (upstream's
    /// `FuzzyModeNormalizer`); off, the entry names the resource key exactly,
    /// a bare id being the default resource (`id#0#`).
    pub fn with_fuzzy(mut self, fuzzy: bool) -> Self {
        self.fuzzy = fuzzy;
        self
    }

    /// The same filter read under another mode: what a `/refinedstorage drive`
    /// filter write changes (upstream's `fim` setting).
    pub fn with_mode(mut self, mode: StorageFilterMode) -> Self {
        self.mode = mode;
        self
    }

    /// The same filter with one entry added: a duplicate is not listed twice
    /// (an entry is a name, so a second copy matches nothing the first does
    /// not), and an add past [`STORAGE_FILTER_ENTRIES`] is refused, naming the
    /// cap.
    ///
    /// # Errors
    ///
    /// An empty entry, or a tenth entry: the filter container upstream creates
    /// for a filter has nine slots.
    pub fn with_entry(mut self, entry: &str) -> Result<StorageFilter, String> {
        let entry = entry.trim();
        if entry.is_empty() {
            return Err("A filter entry needs a resource id.".to_owned());
        }
        if self.entries.iter().any(|listed| listed == entry) {
            return Ok(self);
        }
        if self.entries.len() >= STORAGE_FILTER_ENTRIES {
            return Err(format!(
                "The filter holds at most {STORAGE_FILTER_ENTRIES} entries: remove one first."
            ));
        }
        self.entries.push(entry.to_owned());
        Ok(self)
    }

    /// The same filter with `entry` removed (every copy; an entry it does not
    /// name leaves the filter unchanged).
    pub fn without_entry(mut self, entry: &str) -> StorageFilter {
        let entry = entry.trim();
        self.entries.retain(|listed| listed != entry);
        self
    }

    /// The same filter with no entries; its mode and fuzzy flag stay (they are
    /// separate settings, as upstream's `fim` and `fm` are).
    pub fn cleared(mut self) -> StorageFilter {
        self.entries.clear();
        self
    }

    /// Whether the filter matches by item id only.
    pub fn is_fuzzy(&self) -> bool {
        self.fuzzy
    }

    /// The entries the filter names.
    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    /// The mode the entries are read under.
    pub fn mode(&self) -> StorageFilterMode {
        self.mode
    }

    /// Whether the filter lets `key` (the port's `id#damage#components`
    /// resource key) into the storage. An entry equal to the key names exactly
    /// it; an entry that names only an item id names every damage value and
    /// component of that item (this port's fuzzy default, as the detector's
    /// configured-resource lookup records). Under `Allow` only named resources
    /// pass (an empty allow filter passes nothing, upstream's `Filter.isAllowed`),
    /// under `Block` everything but them (an empty block filter passes
    /// everything, upstream's default).
    pub fn allows(&self, key: &str) -> bool {
        let listed = self.entries.iter().any(|entry| self.matches(entry, key));
        match self.mode {
            StorageFilterMode::Allow => listed,
            StorageFilterMode::Block => !listed,
        }
    }

    /// Whether one filter entry names `key` (see [`entry_names`]).
    fn matches(&self, entry: &str, key: &str) -> bool {
        entry_names(entry, key, self.fuzzy)
    }
}

/// Whether one filter entry names `key`. Fuzzy mode compares item ids only
/// (upstream's `FuzzyModeNormalizer`: a filter entry and a resource of the
/// same item match whatever their damage or components). Exact mode compares
/// the resource key itself; a bare id names the default resource (`id#0#`),
/// the encoding this port's item keys use.
fn entry_names(entry: &str, key: &str, fuzzy: bool) -> bool {
    if fuzzy {
        let id = key.split('#').next().unwrap_or(key);
        return entry.split('#').next() == Some(id);
    }
    entry == key || (!entry.contains('#') && key == format!("{entry}#0#"))
}

/// A storage source's access mode (upstream `api/storage/AccessMode`): which
/// direction the network may move items through it. The grid still *views* an
/// extract-only storage's contents, as upstream's enum documents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccessMode {
    /// Insertions and extractions (upstream's default).
    #[default]
    InsertExtract,
    /// Insert-only: the contents stay visible in the grid.
    Insert,
    /// Extract-only.
    Extract,
}

impl AccessMode {
    /// The command spelling (`insert_extract`, `insert`, `extract`).
    pub fn as_str(self) -> &'static str {
        match self {
            AccessMode::InsertExtract => "insert_extract",
            AccessMode::Insert => "insert",
            AccessMode::Extract => "extract",
        }
    }

    /// A command spelling back into a mode; `None` for an unknown one. The
    /// hyphen form (`insert-extract`) is accepted for the underscore.
    pub fn from_name(name: &str) -> Option<Self> {
        let underscore = name.eq_ignore_ascii_case("insert_extract");
        let hyphen = name.eq_ignore_ascii_case("insert-extract");
        if underscore || hyphen {
            Some(AccessMode::InsertExtract)
        } else if name.eq_ignore_ascii_case("insert") {
            Some(AccessMode::Insert)
        } else if name.eq_ignore_ascii_case("extract") {
            Some(AccessMode::Extract)
        } else {
            None
        }
    }

    /// The saved int (upstream `AccessModeSettings`: 0 insert/extract, 1
    /// insert, 2 extract); an unknown int is upstream's default.
    pub fn from_saved(value: i32) -> Self {
        match value {
            1 => AccessMode::Insert,
            2 => AccessMode::Extract,
            _ => AccessMode::InsertExtract,
        }
    }

    /// The int this mode saves as (upstream `AccessModeSettings`).
    pub fn saved(self) -> i32 {
        match self {
            AccessMode::InsertExtract => 0,
            AccessMode::Insert => 1,
            AccessMode::Extract => 2,
        }
    }

    /// Whether the network may insert through this storage.
    pub fn allows_insert(self) -> bool {
        self != AccessMode::Extract
    }

    /// Whether the network may extract from this storage.
    pub fn allows_extract(self) -> bool {
        self != AccessMode::Insert
    }
}

/// One storage source's configuration (upstream's `StorageConfiguration` +
/// `FilterWithFuzzyMode` saved fields): access mode, void excess, the insert
/// and extract priorities and the filter's fuzzy mode. `Default` is upstream's
/// fresh-block state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StorageConfig {
    /// The access mode.
    pub access: AccessMode,
    /// Whether the excess an ALLOW filter cannot store is destroyed.
    pub void_excess: bool,
    /// The insert priority (higher is filled first).
    pub insert_priority: i32,
    /// The extract priority (higher is emptied first).
    pub extract_priority: i32,
    /// Whether the filter matches by item id only.
    pub fuzzy: bool,
}

impl StorageConfig {
    /// The same disk carrying this configuration.
    pub fn apply<T: Stored>(self, disk: Disk<T>) -> Disk<T> {
        disk.with_access(self.access)
            .with_void_excess(self.void_excess)
            .with_priority(self.insert_priority, self.extract_priority)
            .with_fuzzy(self.fuzzy)
    }
}

/// A network block's redstone mode (upstream `RedstoneMode`): whether the
/// block ignores an incoming redstone signal, works only while it is powered,
/// or works only while it is unpowered. `Default` is IGNORE, upstream's
/// fresh-block state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RedstoneMode {
    /// Works whatever the redstone input is.
    #[default]
    Ignore,
    /// Works only while powered.
    High,
    /// Works only while unpowered.
    Low,
}

impl RedstoneMode {
    /// The mode a command word names (`ignore`, `high`, `low`).
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "ignore" => Some(Self::Ignore),
            "high" => Some(Self::High),
            "low" => Some(Self::Low),
            _ => None,
        }
    }

    /// The word a readout prints.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ignore => "ignore",
            Self::High => "high",
            Self::Low => "low",
        }
    }

    /// The saved int (upstream `RedstoneModeSettings`: IGNORE 0, HIGH 1, LOW 2).
    pub const fn saved(self) -> i32 {
        match self {
            Self::Ignore => 0,
            Self::High => 1,
            Self::Low => 2,
        }
    }

    /// The mode a saved int names; an unknown int is IGNORE, as upstream's
    /// switch reads it.
    pub const fn from_saved(value: i32) -> Self {
        match value {
            1 => Self::High,
            2 => Self::Low,
            _ => Self::Ignore,
        }
    }

    /// Whether the block works with this redstone input (upstream
    /// `RedstoneMode.isActive`): IGNORE always, HIGH only while powered, LOW
    /// only while unpowered.
    pub const fn is_active(self, powered: bool) -> bool {
        match self {
            Self::Ignore => true,
            Self::High => powered,
            Self::Low => !powered,
        }
    }
}

/// One disk drive's saved configuration (upstream's
/// `StorageConfigurationContainer` and `FilterWithFuzzyMode`): the storage
/// settings the drive applies to every disk it holds, the filter entries
/// those disks are read under, and the redstone mode that gates its work.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DriveConfig {
    /// The access mode, void excess and priorities.
    pub config: StorageConfig,
    /// The filter entries and their mode.
    pub filter: StorageFilter,
    /// The redstone mode gating whether the drive works.
    pub redstone: RedstoneMode,
}

impl DriveConfig {
    /// The same disk carrying this drive's settings. The filter is set first:
    /// [`StorageConfig::apply`] then stamps the one saved fuzzy flag onto it,
    /// so an entry matches by item id exactly when the drive's fuzzy is on.
    pub fn apply<T: Stored>(&self, disk: Disk<T>) -> Disk<T> {
        self.config.apply(disk.with_filter(self.filter.clone()))
    }

    /// The configuration after one `/refinedstorage drive` write: `access`
    /// takes an access mode word, `void` and `fuzzy` on/off, `priority` one or
    /// two ints (the insert priority, and the extract one when given),
    /// `redstone` a redstone mode word and `filter` the filter's mode word, or
    /// `add`/`remove`/`clear` with the resource they act on.
    ///
    /// # Errors
    ///
    /// An unknown setting or value, named in the message.
    pub fn with_setting(
        &self,
        setting: &str,
        value: &str,
        second: Option<&str>,
    ) -> Result<DriveConfig, String> {
        let mut config = self.clone();
        match setting.to_ascii_lowercase().as_str() {
            "access" => {
                let Some(access) = AccessMode::from_name(value) else {
                    return Err(format!(
                        "Unknown access mode {value}: use insert_extract, insert or extract."
                    ));
                };
                config.config.access = access;
            }
            "void" => {
                let Some(void_excess) = on_off(value) else {
                    return Err(format!("Unknown value {value} for void: use on or off."));
                };
                config.config.void_excess = void_excess;
            }
            "fuzzy" => {
                let Some(fuzzy) = on_off(value) else {
                    return Err(format!("Unknown value {value} for fuzzy: use on or off."));
                };
                config.config.fuzzy = fuzzy;
            }
            "priority" => {
                let Ok(insert) = value.parse::<i32>() else {
                    return Err(format!("Unknown insert priority {value}: use an integer."));
                };
                config.config.insert_priority = insert;
                if let Some(second) = second {
                    let Ok(extract) = second.parse::<i32>() else {
                        return Err(format!(
                            "Unknown extract priority {second}: use an integer."
                        ));
                    };
                    config.config.extract_priority = extract;
                }
            }
            "redstone" => {
                let Some(mode) = RedstoneMode::from_name(value) else {
                    return Err(format!(
                        "Unknown redstone mode {value}: use ignore, high or low."
                    ));
                };
                config.redstone = mode;
            }
            "filter" => match value.to_ascii_lowercase().as_str() {
                "add" => {
                    let Some(entry) = second else {
                        return Err("Usage: filter add <resource>.".to_owned());
                    };
                    config.filter = config.filter.with_entry(entry)?;
                }
                "remove" => {
                    let Some(entry) = second else {
                        return Err("Usage: filter remove <resource>.".to_owned());
                    };
                    config.filter = config.filter.without_entry(entry);
                }
                "clear" => config.filter = config.filter.cleared(),
                _ => {
                    let Some(mode) = StorageFilterMode::from_name(value) else {
                        return Err(format!(
                            "Unknown filter setting {value}: use allow, block, add <resource>, \
                             remove <resource> or clear."
                        ));
                    };
                    config.filter = config.filter.with_mode(mode);
                }
            },
            other => {
                return Err(format!(
                    "Unknown drive setting {other}: use access, void, priority, redstone, \
                     filter or fuzzy."
                ));
            }
        }
        Ok(config)
    }
}

/// A grid's saved configuration: upstream keeps the redstone mode on every
/// network block entity (`AbstractBaseNetworkNodeContainerBlockEntity`), so a
/// grid has this one field of its own, saved as `rm` like the drive's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridConfig {
    /// The redstone mode gating whether the grid works.
    pub redstone: RedstoneMode,
}

impl GridConfig {
    /// The configuration after one `/refinedstorage grid <pos> redstone <mode>`
    /// write.
    ///
    /// # Errors
    ///
    /// An unknown mode, named in the message.
    pub fn with_redstone(&self, value: &str) -> Result<GridConfig, String> {
        let Some(mode) = RedstoneMode::from_name(value) else {
            return Err(format!(
                "Unknown redstone mode {value}: use ignore, high or low."
            ));
        };
        Ok(GridConfig { redstone: mode })
    }
}

/// A storage block's saved configuration: its storage settings plus the
/// redstone mode upstream keeps on every network block entity
/// (`AbstractBaseNetworkNodeContainerBlockEntity`), saved as `rm` like the
/// drive's and the grid's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StorageBlockConfig {
    /// The storage settings the network applies to its disk.
    pub storage: StorageConfig,
    /// The redstone mode gating whether the block works.
    pub redstone: RedstoneMode,
}

impl StorageBlockConfig {
    /// The same disk carrying this block's storage settings.
    pub fn apply<T: Stored>(&self, disk: Disk<T>) -> Disk<T> {
        self.storage.apply(disk)
    }

    /// Whether the block works with this redstone input (upstream
    /// `calculateActive`): its mode against the signal.
    pub const fn is_active(&self, powered: bool) -> bool {
        self.redstone.is_active(powered)
    }

    /// The configuration after one `/refinedstorage storage <pos> redstone
    /// <mode>` write.
    ///
    /// # Errors
    ///
    /// An unknown mode, named in the message.
    pub fn with_redstone(&self, value: &str) -> Result<StorageBlockConfig, String> {
        let Some(mode) = RedstoneMode::from_name(value) else {
            return Err(format!(
                "Unknown redstone mode {value}: use ignore, high or low."
            ));
        };
        Ok(StorageBlockConfig {
            redstone: mode,
            ..self.clone()
        })
    }
}

/// An on/off (or true/false) command word.
fn on_off(text: &str) -> Option<bool> {
    if text.eq_ignore_ascii_case("on") || text.eq_ignore_ascii_case("true") {
        Some(true)
    } else if text.eq_ignore_ascii_case("off") || text.eq_ignore_ascii_case("false") {
        Some(false)
    } else {
        None
    }
}

/// The detector's charge in FE per tick (upstream `DefaultEnergyUsage.DETECTOR`).
pub const DETECTOR_USAGE: u32 = 2;

/// The comparison a detector applies to the network's amount of its configured
/// resource (upstream `api/network/impl/node/detector/DetectorMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectorMode {
    Under,
    Equal,
    Above,
}

/// Whether a detector's comparison holds given the network amount of its
/// configured resource (upstream `DetectorNetworkNode.isActivated`: `UNDER` is
/// strictly less, `EQUAL` exact, `ABOVE` strictly greater than the set value).
#[must_use]
pub fn detector_activated(mode: DetectorMode, in_network: u64, threshold: u64) -> bool {
    match mode {
        DetectorMode::Under => in_network < threshold,
        DetectorMode::Equal => in_network == threshold,
        DetectorMode::Above => in_network > threshold,
    }
}

/// The network amount a detector reads for its configured resource: fuzzy off
/// sums only the exact resource key (upstream's `DetectorAmountStrategyImpl`
/// over `RootStorage.get`), fuzzy on sums every resource of the same item id
/// (upstream's `FuzzyDetectorAmountStrategy` over `FuzzyRootStorage.getFuzzy`).
#[must_use]
pub fn detector_amount<'a>(
    entries: impl IntoIterator<Item = (&'a str, u64)>,
    configured: &str,
    fuzzy: bool,
) -> u64 {
    entries
        .into_iter()
        .filter(|(key, _)| entry_names(configured, key, fuzzy))
        .map(|(_, count)| count)
        .sum()
}

/// The redstone level a detector emits (upstream `DetectorBlock.getSignal`:
/// 15 when its `POWERED` state is set, 0 otherwise).
#[must_use]
pub fn detector_signal(activated: bool) -> u32 {
    if activated { 15 } else { 0 }
}

/// The redstone answers a detector gives from its `powered` state.
///
/// Upstream `DetectorBlock` overrides `isSignalSource` (always true: redstone
/// dust beside a detector connects even while it is unpowered) and `getSignal`
/// (15 while `POWERED`, 0 otherwise), but not `getDirectSignal`, so the strong
/// query stays vanilla's 0. The analog pair carries the same boolean for a
/// comparator: the engine asks `has_analog_output` before `analog_output`, and
/// upstream's comparator path reaches the same 15 through `getSignal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DetectorRedstone {
    /// `BlockState.isSignalSource`.
    pub signal_source: bool,
    /// The weak signal (`BlockState.getSignal`), answered on every face.
    pub weak_signal: u32,
    /// The strong signal (`BlockState.getDirectSignal`).
    pub strong_signal: u32,
    /// `BlockState.getAnalogOutputSignal`, what a comparator reads.
    pub analog_output: u32,
}

/// The redstone a detector gives: a signal source on every state, 15 weak and
/// analog while powered, and no strong signal at all.
#[must_use]
pub fn detector_redstone(powered: bool) -> DetectorRedstone {
    DetectorRedstone {
        signal_source: true,
        weak_signal: detector_signal(powered),
        strong_signal: 0,
        analog_output: detector_signal(powered),
    }
}

// --- the detector's menu (slice 39) ----------------------------------------

/// The detector menu's mode button: one press cycles
/// UNDER -> EQUAL -> ABOVE -> UNDER (upstream `DetectorModeSideButtonWidget.toggle`).
pub const DETECTOR_MODE_BUTTON: i32 = 0;

/// The detector menu's amount increments as (button id, delta): upstream's
/// amount screen `withIncrementsTop(1, 10, 64)` and
/// `withIncrementsBottom(-1, -10, -64)`.
pub const DETECTOR_AMOUNT_BUTTONS: [(i32, i64); 6] =
    [(1, 1), (2, 10), (3, 64), (4, -1), (5, -10), (6, -64)];

/// The detector menu's focus-only press: a click on the amount field. The
/// field's text lives on the client, which is what it focuses; the server
/// has nothing to do with it.
pub const DETECTOR_FOCUS_BUTTON: i32 = 7;

/// The detector menu's fuzzy button: flips the filter's fuzzy mode (upstream
/// `DetectorScreen`'s `FuzzyModeSideButtonWidget` over the `FUZZY_MODE`
/// property).
pub const DETECTOR_FUZZY_BUTTON: i32 = 8;

/// A typed amount's button id is this base plus the value: a menu button
/// carries one int, so the field's committed number travels as the id
/// (upstream sends it as its own packet).
pub const DETECTOR_AMOUNT_COMMIT: i32 = 1000;

/// The largest amount the commit id can carry.
pub const DETECTOR_AMOUNT_MAX: u64 = (i32::MAX as u64) - (DETECTOR_AMOUNT_COMMIT as u64);

/// One press of a detector menu control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectorPress {
    /// The mode button.
    Mode,
    /// An amount increment.
    Amount(i64),
    /// A click on the amount field.
    Focus,
    /// The fuzzy button.
    Fuzzy,
    /// A typed amount committed from the field.
    Commit(u64),
    /// An id that is not this menu's.
    Unknown,
}

/// The press a menu button id names.
#[must_use]
pub fn detector_press(id: i32) -> DetectorPress {
    if id == DETECTOR_MODE_BUTTON {
        return DetectorPress::Mode;
    }
    if id == DETECTOR_FOCUS_BUTTON {
        return DetectorPress::Focus;
    }
    if id == DETECTOR_FUZZY_BUTTON {
        return DetectorPress::Fuzzy;
    }
    if let Some((_, delta)) = DETECTOR_AMOUNT_BUTTONS
        .iter()
        .find(|(button, _)| *button == id)
    {
        return DetectorPress::Amount(*delta);
    }
    if id >= DETECTOR_AMOUNT_COMMIT {
        return DetectorPress::Commit(u64::try_from(id - DETECTOR_AMOUNT_COMMIT).unwrap_or(0));
    }
    DetectorPress::Unknown
}

/// The mode and amount after a press: the mode cycles, an increment stops at
/// zero, and a typed amount is taken as given.
#[must_use]
pub fn apply_detector_press(
    press: DetectorPress,
    mode: DetectorMode,
    amount: u64,
) -> (DetectorMode, u64) {
    match press {
        DetectorPress::Mode => (cycle_detector_mode(mode), amount),
        DetectorPress::Amount(delta) => (mode, amount.saturating_add_signed(delta)),
        DetectorPress::Commit(value) => (mode, value),
        DetectorPress::Focus | DetectorPress::Fuzzy | DetectorPress::Unknown => (mode, amount),
    }
}

/// The fuzzy state after a press: the fuzzy button toggles it, anything else
/// leaves it alone.
#[must_use]
pub fn apply_detector_fuzzy(press: DetectorPress, fuzzy: bool) -> bool {
    match press {
        DetectorPress::Fuzzy => !fuzzy,
        _ => fuzzy,
    }
}

/// The detector mode after the mode button: upstream's toggle
/// UNDER -> EQUAL -> ABOVE -> UNDER.
#[must_use]
pub fn cycle_detector_mode(mode: DetectorMode) -> DetectorMode {
    match mode {
        DetectorMode::Under => DetectorMode::Equal,
        DetectorMode::Equal => DetectorMode::Above,
        DetectorMode::Above => DetectorMode::Under,
    }
}

/// The mode's name, as the menu draws it and `/refinedstorage info` prints it.
#[must_use]
pub fn detector_mode_name(mode: DetectorMode) -> &'static str {
    match mode {
        DetectorMode::Under => "under",
        DetectorMode::Equal => "equal",
        DetectorMode::Above => "above",
    }
}

/// The mode a saved name names; anything unrecognised is upstream's default
/// EQUAL (`DetectorNetworkNode.mode = DetectorMode.EQUAL`).
#[must_use]
pub fn detector_mode(name: &str) -> DetectorMode {
    if name.eq_ignore_ascii_case("under") {
        DetectorMode::Under
    } else if name.eq_ignore_ascii_case("above") {
        DetectorMode::Above
    } else {
        DetectorMode::Equal
    }
}

/// The data slots the detector menu declares: the mode, the amount in two
/// 16-bit halves and the fuzzy flag.
pub const DETECTOR_DATA_SLOTS: usize = 4;

/// The menu data a detector screen reads: the mode's index, the amount in
/// two 16-bit halves (menu data slots are 16-bit on the wire, so a value over
/// 65,535 is split rather than wrapped) and the fuzzy flag.
#[must_use]
pub fn detector_menu_data(
    mode: DetectorMode,
    amount: u64,
    fuzzy: bool,
) -> [i32; DETECTOR_DATA_SLOTS] {
    let mode = match mode {
        DetectorMode::Under => 0,
        DetectorMode::Equal => 1,
        DetectorMode::Above => 2,
    };
    let shown = u32::try_from(amount).unwrap_or(u32::MAX);
    let fuzzy = if fuzzy { 1 } else { 0 };
    [mode, (shown & 0xFFFF) as i32, (shown >> 16) as i32, fuzzy]
}

/// The mode in menu data (EQUAL when absent, the default).
#[must_use]
pub fn detector_data_mode(data: &[i32]) -> DetectorMode {
    match data.first().copied().unwrap_or(1) {
        0 => DetectorMode::Under,
        2 => DetectorMode::Above,
        _ => DetectorMode::Equal,
    }
}

/// The amount in menu data, the two halves back together.
#[must_use]
pub fn detector_data_amount(data: &[i32]) -> u64 {
    let half = |index: usize| -> u64 {
        let value = data.get(index).copied().unwrap_or(0).max(0) as u32;
        u64::from(value & 0xFFFF)
    };
    (half(2) << 16) | half(1)
}

/// The fuzzy flag in menu data (off when absent).
#[must_use]
pub fn detector_data_fuzzy(data: &[i32]) -> bool {
    data.get(3).copied().unwrap_or(0) != 0
}

/// The detector screen's panel: vanilla's 176 wide, the drive's 133 high.
pub const DETECTOR_PANEL: [f32; 2] = [176.0, 133.0];

/// The filter slot's place on the panel.
pub const DETECTOR_SLOT_AT: [f32; 2] = [8.0, 16.0];

/// The player inventory's first row and left column (vanilla's).
pub const DETECTOR_INVENTORY: [f32; 2] = [8.0, 84.0];

/// A control of the detector screen the pointer can hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectorControl {
    /// The mode button.
    Mode,
    /// The amount field.
    Field,
    /// The Set button that commits the field.
    Set,
    /// The fuzzy-mode button.
    Fuzzy,
    /// An amount increment, by its delta.
    Increment(i64),
}

/// Every control's rectangle in panel pixels, `[x, y, width, height]`: the
/// layout the drawing, the hit test and the harness's clicks all read.
pub const DETECTOR_CONTROL_RECTS: [(DetectorControl, [f32; 4]); 10] = [
    (DetectorControl::Mode, [28.0, 16.0, 70.0, 16.0]),
    (DetectorControl::Field, [28.0, 36.0, 70.0, 16.0]),
    (DetectorControl::Set, [102.0, 36.0, 30.0, 16.0]),
    (DetectorControl::Fuzzy, [134.0, 16.0, 34.0, 16.0]),
    (DetectorControl::Increment(1), [8.0, 56.0, 16.0, 14.0]),
    (DetectorControl::Increment(10), [26.0, 56.0, 16.0, 14.0]),
    (DetectorControl::Increment(64), [44.0, 56.0, 16.0, 14.0]),
    (DetectorControl::Increment(-1), [62.0, 56.0, 16.0, 14.0]),
    (DetectorControl::Increment(-10), [80.0, 56.0, 16.0, 14.0]),
    (DetectorControl::Increment(-64), [98.0, 56.0, 16.0, 14.0]),
];

/// Whether `at` is inside `rect` (`[x, y, width, height]`).
#[must_use]
pub fn in_rect(at: [f32; 2], rect: [f32; 4]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

/// The control under a panel-relative point.
#[must_use]
pub fn detector_control_at(at: [f32; 2]) -> Option<DetectorControl> {
    DETECTOR_CONTROL_RECTS
        .iter()
        .find(|(_, rect)| in_rect(at, *rect))
        .map(|(control, _)| *control)
}

/// The centre of a control's rectangle, for the harness's `click-at`
/// (panel origin plus this point).
#[must_use]
pub fn detector_control_center(control: DetectorControl) -> Option<[f32; 2]> {
    DETECTOR_CONTROL_RECTS
        .iter()
        .find(|(candidate, _)| *candidate == control)
        .map(|(_, rect)| [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0])
}

/// The amount field holds at most this many digits.
pub const DETECTOR_FIELD_MAX: usize = 20;

/// Types `c` into the field when it is a digit and the text has room.
/// Returns whether it was taken.
pub fn detector_field_type(text: &mut String, c: char) -> bool {
    if !c.is_ascii_digit() || text.len() >= DETECTOR_FIELD_MAX {
        return false;
    }
    text.push(c);
    true
}

/// Removes the field's last character.
pub fn detector_field_backspace(text: &mut String) {
    text.pop();
}

/// The field's number, or None when it is empty or not a number.
#[must_use]
pub fn detector_field_value(text: &str) -> Option<u64> {
    text.parse().ok()
}

// --- the storage monitor (slice 20) ----------------------------------------

/// A stored or held resource key is `id#damage#components`; a configured item id
/// names the whole id part, whatever the damage or components. This is the port's
/// fuzzy-equivalent attribute handling, shared by the monitor's three rules and
/// by the detector's id-part lookup.
fn same_resource(key: &str, id: &str) -> bool {
    key == id
        || key
            .strip_prefix(id)
            .is_some_and(|rest| rest.starts_with('#'))
}

/// The network amount a monitor displays for its configured resource: the sum
/// of every disk entry whose key names that id (see [`same_resource`]).
#[must_use]
pub fn monitor_amount<'a>(
    entries: impl IntoIterator<Item = (&'a str, u32)>,
    configured: Option<&str>,
) -> u64 {
    let Some(id) = configured else {
        return 0;
    };
    entries
        .into_iter()
        .filter(|(key, _)| same_resource(key, id))
        .map(|(_, count)| u64::from(count))
        .sum()
}

/// What a right-click insert takes from the held stack (upstream
/// `ItemStorageMonitorInsertionStrategy`): only the configured resource is
/// accepted — by the id part of the held stack's `id#damage#components` key —
/// and the whole stack is offered to the network. `None` refuses; `Some(n)` is
/// how many items the network took.
#[must_use]
pub fn monitor_insert(configured: Option<&str>, stack_id: &str, count: u32) -> Option<u32> {
    let id = configured?;
    same_resource(stack_id, id).then_some(count)
}

/// What a front-face extraction takes (upstream
/// `ItemStorageMonitorExtractionStrategy`): a full stack when `full`, else one.
/// `None` refuses (a different resource, or nothing in the network).
#[must_use]
pub fn monitor_extract(
    configured: Option<&str>,
    key: &str,
    available: u32,
    full: bool,
) -> Option<u32> {
    let id = configured?;
    if !same_resource(key, id) || available == 0 {
        return None;
    }
    Some(available.min(if full { STORAGE_MONITOR_STACK } else { 1 }))
}

/// The action a `/refinedstorage monitor` invocation asks for. Upstream reaches the
/// insert and extract through clicks on the block's front face; the pin draws no GUI,
/// so the command's two trailing `word` arguments name the same rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MonitorAction {
    /// No action: print the monitor's parsed readout.
    Readout,
    /// Insert at most `count` of the held stack.
    Insert { count: u32 },
    /// Extract a full stack, or one item when `one`.
    Extract { one: bool },
}

/// Parse the command's two optional trailing `word` arguments into an action.
/// `None` is a refused invocation (an unknown action or a non-numeric count), which
/// the glue answers with the usage line.
///
/// Two `word`s replace the retired `[action:text] [arg:text]`: `text` is greedy, and
/// the pin's `native_server.rs:usage_nodes` refuses a `text` that is not last, so the
/// old usage was left out of the command tree and never dispatched.
#[must_use]
pub fn parse_monitor_action(action: &str, arg: &str) -> Option<MonitorAction> {
    match action {
        "" => Some(MonitorAction::Readout),
        "insert" => arg
            .parse::<u32>()
            .ok()
            .map(|count| MonitorAction::Insert { count }),
        "extract" => Some(MonitorAction::Extract {
            one: arg.eq_ignore_ascii_case("one"),
        }),
        _ => None,
    }
}

/// A monitor's last-read state, cached for the parsed `/refinedstorage info`
/// readout (upstream sends `cf`/`ca`/`cac` to the client for its renderer).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorState {
    pub resource: String,
    pub amount: u64,
    pub active: bool,
    pub usage: u32,
}

/// The interface's intermediate storage slots (upstream `EXPORT_SLOTS = 9` in
/// `InterfaceBlockEntity`); its filter has the same nine entries.
pub const INTERFACE_SLOTS: usize = 9;

/// The most of one resource an interface slot transfers in a work tick
/// (upstream `ItemResourceType.getInterfaceExportLimit() = 64`).
pub const INTERFACE_EXPORT_LIMIT: u32 = 64;

/// The network blocks of the port: the slice's four, the wireless transmitter
/// (slice 3), the two transfer machines (slice 7), the external storage
/// (slice 14), the interface (slice 15), the relay (slice 16) and the four
/// fixed-capacity storage blocks (slice 17).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Controller,
    Cable,
    DiskDrive,
    Grid,
    WirelessTransmitter,
    Importer,
    Exporter,
    ExternalStorage,
    Interface,
    Relay,
    StorageBlock,
    Detector,
    StorageMonitor,
    PortableGrid,
    /// The crafting grid (slice 27): a network grid whose menu carries a 3x3
    /// crafting matrix and a result slot beside the view.
    CraftingGrid,
    /// The pattern grid (slice 28): a network grid whose menu encodes a
    /// crafting pattern from its 3x3 matrix.
    PatternGrid,
}

impl Kind {
    /// The block id this kind is, exactly as the content mod declares it.
    pub fn block_id(self) -> &'static str {
        match self {
            Kind::Controller => "refinedstorage:controller",
            Kind::Cable => "refinedstorage:cable",
            Kind::DiskDrive => "refinedstorage:disk_drive",
            Kind::Grid => "refinedstorage:grid",
            Kind::WirelessTransmitter => "refinedstorage:wireless_transmitter",
            Kind::Importer => "refinedstorage:importer",
            Kind::Exporter => "refinedstorage:exporter",
            Kind::ExternalStorage => "refinedstorage:external_storage",
            Kind::Interface => "refinedstorage:interface",
            Kind::Relay => "refinedstorage:relay",
            Kind::StorageBlock => STORAGE_BLOCK_IDS[0],
            Kind::Detector => DETECTOR_ID,
            Kind::StorageMonitor => STORAGE_MONITOR_ID,
            Kind::PortableGrid => "refinedstorage:portable_grid",
            Kind::CraftingGrid => "refinedstorage:crafting_grid",
            Kind::PatternGrid => "refinedstorage:pattern_grid",
        }
    }

    /// The kind a block id stands for, or none for any other block.
    pub fn from_block(block: &str) -> Option<Kind> {
        [
            Kind::Controller,
            Kind::Cable,
            Kind::DiskDrive,
            Kind::Grid,
            Kind::WirelessTransmitter,
            Kind::Importer,
            Kind::Exporter,
            Kind::ExternalStorage,
            Kind::Interface,
            Kind::Relay,
            Kind::Detector,
            Kind::StorageMonitor,
            Kind::PortableGrid,
            Kind::CraftingGrid,
            Kind::PatternGrid,
        ]
        .into_iter()
        .find(|kind| kind.block_id() == block)
        .or_else(|| {
            DYED_CONTROLLERS
                .contains(&block)
                .then_some(Kind::Controller)
        })
        .or_else(|| {
            DYED_CABLES
                .iter()
                .any(|(id, _)| *id == block)
                .then_some(Kind::Cable)
        })
        .or_else(|| DYED_GRIDS.contains(&block).then_some(Kind::Grid))
        .or_else(|| DYED_DETECTORS.contains(&block).then_some(Kind::Detector))
        .or_else(|| {
            DYED_CRAFTING_GRIDS
                .contains(&block)
                .then_some(Kind::CraftingGrid)
        })
        .or_else(|| {
            DYED_PATTERN_GRIDS
                .contains(&block)
                .then_some(Kind::PatternGrid)
        })
        .or_else(|| {
            STORAGE_BLOCK_IDS
                .contains(&block)
                .then_some(Kind::StorageBlock)
        })
    }

    /// The human name a machine's info line leads with, for the two kinds that
    /// transfer; `None` for every other block.
    pub fn machine_name(self) -> Option<&'static str> {
        match self {
            Kind::Importer => Some("Importer"),
            Kind::Exporter => Some("Exporter"),
            Kind::Interface => Some("Interface"),
            Kind::Detector => Some("Detector"),
            Kind::StorageMonitor => Some("Storage monitor"),
            Kind::PortableGrid => Some("Portable Grid"),
            Kind::CraftingGrid => Some("Crafting Grid"),
            Kind::PatternGrid => Some("Pattern Grid"),
            _ => None,
        }
    }
}

/// A face of a block, in the order [`neighbours`] lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    North,
    East,
    South,
    West,
    Up,
    Down,
}

impl Face {
    /// The block offset one step out of this face.
    pub fn offset(self) -> [i32; 3] {
        match self {
            Face::North => [0, 0, -1],
            Face::East => [1, 0, 0],
            Face::South => [0, 0, 1],
            Face::West => [-1, 0, 0],
            Face::Up => [0, 1, 0],
            Face::Down => [0, -1, 0],
        }
    }

    /// The face across the block.
    pub fn opposite(self) -> Face {
        match self {
            Face::North => Face::South,
            Face::East => Face::West,
            Face::South => Face::North,
            Face::West => Face::East,
            Face::Up => Face::Down,
            Face::Down => Face::Up,
        }
    }

    /// The face a `facing`/`direction` state property value names, none for any
    /// other value.
    pub fn from_property(value: &str) -> Option<Face> {
        [
            Face::North,
            Face::East,
            Face::South,
            Face::West,
            Face::Up,
            Face::Down,
        ]
        .into_iter()
        .find(|face| face.property() == value)
    }

    /// The face a unit block offset names, none for anything else.
    pub fn from_offset(offset: [i32; 3]) -> Option<Face> {
        [
            Face::North,
            Face::East,
            Face::South,
            Face::West,
            Face::Up,
            Face::Down,
        ]
        .into_iter()
        .find(|face| face.offset() == offset)
    }

    /// The state property value this face is written as.
    pub fn property(self) -> &'static str {
        match self {
            Face::North => "north",
            Face::East => "east",
            Face::South => "south",
            Face::West => "west",
            Face::Up => "up",
            Face::Down => "down",
        }
    }
}

/// A block the flood fill reads: its kind, and, for a wireless transmitter, the
/// one face it joins the network through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Node {
    pub kind: Kind,
    /// `Some` for a block that joins through one face only (upstream's
    /// `WirelessTransmitterConnectionStrategy`, or a relay's output node),
    /// `None` for every other node.
    pub face: Option<Face>,
    /// `Some` for a block that joins through every face **except** this one
    /// (upstream's `RelayInputConnectionStrategy`), `None` for every other node.
    pub except: Option<Face>,
    /// `Some(dye)` for a dyed cable; `None` for every other block, including
    /// the default gray cable, which connects to every colour (upstream's
    /// `ColoredConnectionStrategy`: two dyed cables join only when they share
    /// a colour, and the default colour always accepts).
    pub color: Option<&'static str>,
}

impl Node {
    /// A node that joins on all six sides.
    pub fn plain(kind: Kind) -> Self {
        Node {
            kind,
            face: None,
            except: None,
            color: None,
        }
    }

    /// A node that joins through `face` only.
    pub fn facing(kind: Kind, face: Face) -> Self {
        Node {
            kind,
            face: Some(face),
            except: None,
            color: None,
        }
    }

    /// A node that joins through every face except `face` (the relay's input
    /// node, upstream's `RelayInputConnectionStrategy` with pass-through off).
    pub fn all_but(kind: Kind, face: Face) -> Self {
        Node {
            kind,
            face: None,
            except: Some(face),
            color: None,
        }
    }

    /// The same node, dyed: a cable of `color` (upstream's `ColoredConnectionStrategy`,
    /// whose `colorsAllowConnecting` refuses a differently dyed neighbour
    /// unless one of the two is the default colour).
    pub fn colored(mut self, color: &'static str) -> Self {
        self.color = Some(color);
        self
    }
}

/// The node a detector is: it joins on every side but the back of the face
/// its `direction` points at. Upstream's `DetectorConnectionStrategy` refuses
/// an incoming connection whose direction is `myDirection.getOpposite()` and
/// skips that same face when looking outward; without a readable direction it
/// joins every side.
#[must_use]
pub fn detector_node(direction: Option<Face>) -> Node {
    match direction {
        Some(face) => Node::all_but(Kind::Detector, face.opposite()),
        None => Node::plain(Kind::Detector),
    }
}

/// The offset from one position to a face neighbour of it.
fn offset(from: [i32; 3], to: [i32; 3]) -> [i32; 3] {
    [to[0] - from[0], to[1] - from[1], to[2] - from[2]]
}

/// Whether two face-adjacent nodes link: every network block takes every side,
/// except a wireless transmitter, which joins through its facing side only and
/// then only when the neighbour on that side is the one asking (upstream's
/// `canAcceptIncomingConnection`: `incomingDirection == myDirection`).
pub fn links(from: Node, to: Node, step: [i32; 3]) -> bool {
    let back = [-step[0], -step[1], -step[2]];
    let leaves = match from.face {
        Some(face) => face.offset() == step,
        None => from.except.is_none_or(|face| face.offset() != step),
    };
    let arrives = match to.face {
        Some(face) => face.offset() == back,
        None => to.except.is_none_or(|face| face.offset() != back),
    };
    // Two dyed cables of different colours do not join; the default colour
    // (no colour) joins every one (upstream's `colorsAllowConnecting`).
    let colors = match (from.color, to.color) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    };
    leaves && arrives && colors
}

/// The nodes a position contributes to a flood fill. A single node and an
/// `Option<Node>` convert straight into one; a position with two nodes (a relay
/// block holds an input and an output node) contributes both.
pub trait IntoNodes {
    fn into_nodes(self) -> Vec<Node>;
}

impl IntoNodes for Node {
    fn into_nodes(self) -> Vec<Node> {
        vec![self]
    }
}

impl IntoNodes for Option<Node> {
    fn into_nodes(self) -> Vec<Node> {
        self.into_iter().collect()
    }
}

impl IntoNodes for Vec<Node> {
    fn into_nodes(self) -> Vec<Node> {
        self
    }
}

/// The six face neighbours of a position, in the order
/// `north, east, south, west, up, down`.
pub fn neighbours(pos: [i32; 3]) -> [[i32; 3]; 6] {
    [
        [pos[0], pos[1], pos[2] - 1],
        [pos[0] + 1, pos[1], pos[2]],
        [pos[0], pos[1], pos[2] + 1],
        [pos[0] - 1, pos[1], pos[2]],
        [pos[0], pos[1] + 1, pos[2]],
        [pos[0], pos[1] - 1, pos[2]],
    ]
}

/// One connected network: the blocks reachable from some start block through
/// face-adjacent network blocks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Network {
    pub nodes: Vec<(Kind, [i32; 3])>,
    /// True when the flood fill hit [`NETWORK_CAP`] and the list is cut.
    #[allow(
        dead_code,
        reason = "the runtime tests read it; slice 1 has no oversized network"
    )]
    pub truncated: bool,
}

impl Network {
    /// A network with a controller is online; without one nothing in it works
    /// (upstream: the controller is the network's root, and every node is
    /// inactive without it).
    pub fn online(&self) -> bool {
        self.nodes.iter().any(|(kind, _)| *kind == Kind::Controller)
    }

    /// Whether this network contains a block at `pos`. A relay block appears in
    /// both of the networks it bridges, once per node; the node's role is which
    /// side's network contains its output-face neighbour (the output node's
    /// connection rule). `/refinedstorage info` at the relay visits both roles,
    /// so a caller must also deduplicate positions.
    pub fn contains(&self, pos: [i32; 3]) -> bool {
        self.nodes.iter().any(|(_, at)| *at == pos)
    }

    /// The block positions of one kind, in visit order.
    pub fn of_kind(&self, kind: Kind) -> impl Iterator<Item = [i32; 3]> + '_ {
        self.nodes
            .iter()
            .filter(move |(k, _)| *k == kind)
            .map(|(_, pos)| *pos)
    }

    /// How many blocks of one kind the network holds.
    pub fn count(&self, kind: Kind) -> usize {
        self.nodes.iter().filter(|(k, _)| *k == kind).count()
    }

    /// The network's root: the controller's position (upstream's
    /// `AbstractNetworkNode.getRoot`), the smallest one when the flood fill
    /// found more than one, so the answer does not depend on where the fill
    /// started. `None` for a network with no controller — such a network is
    /// offline and its views are empty, so nothing is ever promised on it.
    pub fn anchor(&self) -> Option<[i32; 3]> {
        self.of_kind(Kind::Controller).min()
    }
}

/// Flood fill the network `start` belongs to. `at` answers the node at a position
/// from the world (none for a non-network or unloaded block); `start` itself must
/// be a network block.
pub fn network<N: IntoNodes>(start: [i32; 3], mut at: impl FnMut([i32; 3]) -> N) -> Network {
    let mut out = Network::default();
    let start_nodes = at(start).into_nodes();
    if start_nodes.is_empty() {
        return out;
    }
    // Identity is (node, position): a relay block holds two distinct nodes at
    // one position, and only the one a step actually reaches joins the fill.
    let mut seen = std::collections::HashSet::new();
    let mut queue = std::collections::VecDeque::new();
    for node in start_nodes {
        seen.insert((node, start));
        queue.push_back((node, start));
    }
    while let Some((node, pos)) = queue.pop_front() {
        if out.nodes.len() >= NETWORK_CAP {
            out.truncated = true;
            break;
        }
        out.nodes.push((node.kind, pos));
        for next in neighbours(pos) {
            let step = offset(pos, next);
            for next_node in at(next).into_nodes() {
                if seen.contains(&(next_node, next)) || !links(node, next_node, step) {
                    continue;
                }
                seen.insert((next_node, next));
                queue.push_back((next_node, next));
            }
        }
    }
    out
}

/// Why a network-bound use through a wireless transmitter was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// The user and the transmitter are in different dimensions.
    DifferentDimension,
    /// The transmitter's network has no controller, so every node of it is
    /// inactive.
    Offline,
    /// The transmitter's network cannot pay the transmitter's charge, so the
    /// node is inactive (upstream's `stored >= getEnergyUsage()` gate).
    NoEnergy { stored: u32, usage: u32 },
    /// The wireless grid item's own buffer cannot pay for the use it is being
    /// put to (upstream's `ItemEnergyStorage` on the wireless grid).
    NoItemEnergy { stored: u32, cost: u32 },
    /// The user is further from the transmitter's block than its range.
    OutOfRange { distance: f64, range: u32 },
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::DifferentDimension => write!(f, "different dimension"),
            Refusal::Offline => write!(f, "the network is offline"),
            Refusal::NoEnergy { stored, usage } => {
                write!(f, "not enough energy: {stored} of {usage} FE")
            }
            Refusal::NoItemEnergy { stored, cost } => {
                write!(f, "not enough item energy: {stored} of {cost} FE")
            }
            Refusal::OutOfRange { distance, range } => {
                write!(f, "out of range: {distance:.1} > {range} blocks")
            }
        }
    }
}

/// The distance from a player's position to a transmitter's block, as upstream
/// measures it: the square root of three squared coordinate differences, the
/// transmitter at its integer block position and the player at their own.
pub fn distance(from: [f64; 3], block: [i32; 3]) -> f64 {
    let dx = f64::from(block[0]) - from[0];
    let dy = f64::from(block[1]) - from[1];
    let dz = f64::from(block[2]) - from[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Whether a network-bound use may use the network a wireless transmitter
/// exposes. `online` is whether the transmitter's component has a controller
/// (otherwise every node of it is inactive); `same_dimension` whether the user
/// and the transmitter are in one dimension; `energy` what the network holds
/// against the transmitter's own charge; `distance` the value [`distance`]
/// answered; `range` the transmitter's range in blocks.
///
/// The checks run in upstream's order (`NetworkItemPlayerValidator.isValid`):
/// dimension first, then the node's activeness — which is the controller's
/// presence and then the energy gate, upstream's `calculateActive` — then the
/// range, so a use in another dimension is refused as such even when the
/// transmitter is offline too, and a use with no energy is refused as such
/// before the range is even asked. The boundary is inclusive, as upstream's
/// `<=` is.
pub fn admit(
    online: bool,
    same_dimension: bool,
    energy: Energy,
    distance: f64,
    range: u32,
) -> Result<(), Refusal> {
    if !same_dimension {
        return Err(Refusal::DifferentDimension);
    }
    if !online {
        return Err(Refusal::Offline);
    }
    if !energy.energized() {
        return Err(Refusal::NoEnergy {
            stored: energy.stored,
            usage: energy.usage,
        });
    }
    if distance > f64::from(range) {
        return Err(Refusal::OutOfRange { distance, range });
    }
    Ok(())
}

/// The range a wireless transmitter reaches with `range_upgrades` range
/// upgrades in its upgrade slots, and `creative` whether a creative range
/// upgrade is among them.
///
/// Upstream composes three modifiers (`CompositeWirelessTransmitterRangeModifier`):
/// the base range (`WIRELESS_TRANSMITTER_BASE_RANGE`, 16), then
/// `range + amount * rangeUpgradeRange` per range upgrade, then
/// `Integer.MAX_VALUE` when the creative upgrade is present (it has the highest
/// priority, so it wins over any number of range upgrades). A count past
/// [`MAX_RANGE_UPGRADES`] is capped: upstream's container refuses a fifth range
/// upgrade, and a stray stack must not raise the range past it either.
pub fn upgraded_range(range_upgrades: u32, creative: bool) -> u32 {
    if creative {
        return CREATIVE_RANGE;
    }
    WIRELESS_RANGE + RANGE_PER_UPGRADE * range_upgrades.min(MAX_RANGE_UPGRADES)
}

/// How a range reads in the port's messages: in blocks, or `unlimited` for the
/// creative range, which no finite distance exceeds.
pub fn range_label(range: u32) -> String {
    if range >= CREATIVE_RANGE {
        return "unlimited".to_owned();
    }
    format!("{range} blocks")
}

// --- the transfer machines (slice 7) --------------------------------------

/// The ticks one work pass takes with no speed upgrade (upstream
/// `UpgradeContainer.DEFAULT_WORK_TICK_RATE`, 9).
pub const WORK_TICK_RATE: u32 = 9;

/// The ticks each speed upgrade removes from the work interval (upstream
/// `UpgradeContainer.notifyListener`: `defaultWorkTickRate - (amount * 2)`).
pub const SPEED_TICK_REDUCTION: u32 = 2;

/// The most speed upgrades a machine counts (upstream's `IMPORTER`/`EXPORTER`
/// registration: `speedUpgrade`, `maxAmount` 4).
pub const MAX_SPEED_UPGRADES: u32 = 4;

/// The most stack upgrades a machine counts (upstream's registration has no
/// `maxAmount`, so the container's four slots cap it; one is all that changes
/// the quota, and its recipe is one per machine).
pub const MAX_STACK_UPGRADES: u32 = 1;

/// The items one work pass moves with no stack upgrade (upstream's
/// `ItemHandlerImporterTransferStrategyFactory`/`ItemHandlerExporterTransferStrategyFactory`:
/// a single amount of 1).
pub const BASE_TRANSFER: u32 = 1;

/// The items one work pass moves with a stack upgrade (the same factories: a
/// single amount of 64).
pub const STACK_TRANSFER: u32 = 64;

/// The ticks between two work passes with `speed_upgrades` in the machine:
/// 9 at none, 7, 5, 3, and 1 from four on (upstream's throttled ticker, which
/// never counts a fifth).
pub fn work_interval(speed_upgrades: u32) -> u32 {
    WORK_TICK_RATE - SPEED_TICK_REDUCTION * speed_upgrades.min(MAX_SPEED_UPGRADES)
}

/// How many items one work pass may move with `stack_upgrades` in the machine.
pub fn transfer_quota(stack_upgrades: u32) -> u32 {
    if stack_upgrades >= MAX_STACK_UPGRADES {
        STACK_TRANSFER
    } else {
        BASE_TRANSFER
    }
}

/// Whether a work pass falls on this tick: upstream's ticker works when
/// `workTicks++ % workTickRate == 0`, so the first tick it sees works and the
/// rest follow every `interval` ticks.
pub fn work_due(ticks: u64, interval: u32) -> bool {
    ticks.is_multiple_of(u64::from(interval))
}

/// Whether a filter of resource keys lets `key` through (upstream's `Filter`
/// in its default `BLOCK` mode: an empty filter blocks nothing, so everything
/// is allowed, and a listed key is the only thing that is not).
pub fn allows(filter: &[String], key: &str) -> bool {
    !filter.iter().any(|blocked| blocked == key)
}

/// What an importer's work pass takes from its source: the first slot whose
/// resource the filter allows, and up to `quota` of it, capped by the slot's
/// own count. `None` when nothing is allowed or the source is empty.
pub fn import_plan(
    source: &[Option<(String, u32)>],
    filter: &[String],
    quota: u32,
) -> Option<(usize, String, u32)> {
    for (slot, entry) in source.iter().enumerate() {
        let Some((key, count)) = entry else {
            continue;
        };
        if *count == 0 || !allows(filter, key) {
            continue;
        }
        return Some((slot, key.clone(), quota.min(*count)));
    }
    None
}

/// What an exporter's work pass pushes: the first filter entry the network
/// holds, and up to `quota` of it, capped by the network's stock. `None` when
/// the filter is empty (upstream's exporter has one task per filter entry, so
/// no entry means no work) or nothing it names is held.
pub fn export_plan(filter: &[String], held: &[(String, u64)], quota: u32) -> Option<(String, u32)> {
    for key in filter {
        let Some((_, amount)) = held.iter().find(|(resource, _)| resource == key) else {
            continue;
        };
        if *amount == 0 {
            continue;
        }
        let capped = u32::try_from(*amount).unwrap_or(u32::MAX);
        return Some((key.clone(), quota.min(capped)));
    }
    None
}

/// A machine's `/refinedstorage info` line: its name and position, the two
/// upgrade counts, the work interval the speed upgrades set, and how many
/// filter entries it holds.
pub fn machine_readout(
    name: &str,
    pos: [i32; 3],
    speed_upgrades: u32,
    stack_upgrades: u32,
    filters: usize,
) -> String {
    let interval = work_interval(speed_upgrades);
    let plural = |count: usize| if count == 1 { "" } else { "s" };
    format!(
        "{name} at {},{},{}: {speed_upgrades} speed upgrade{}, {stack_upgrades} stack upgrade{}, work interval {interval} tick{}, {filters} filter{}",
        pos[0],
        pos[1],
        pos[2],
        plural(speed_upgrades as usize),
        plural(stack_upgrades as usize),
        plural(interval as usize),
        plural(filters),
    )
}

/// What a stored entry must answer for the network to treat it as one resource.
pub trait Stored: Clone {
    /// The identity of the resource: two entries with the same key are
    /// different amounts of the same thing (the item id and its components).
    fn key(&self) -> String;
    /// How many items the entry holds.
    fn count(&self) -> u32;
    /// The same resource with another count.
    fn with_count(&self, count: u32) -> Self;
}

/// A storage disk's capacity: a finite room in items, or the creative disk's
/// unlimited marker (upstream `ItemStorageVariant.CREATIVE`'s `@Nullable Long
/// capacity` of `null`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskCapacity {
    /// Room for this many items.
    Items(u64),
    /// No ceiling: the creative disk (`creative_storage_disk`).
    Unlimited,
}

impl DiskCapacity {
    /// The items this disk can hold in total (`u64::MAX` for the creative
    /// disk, whose `insert` therefore never refuses an amount).
    pub fn room(self) -> u64 {
        match self {
            DiskCapacity::Items(items) => items,
            // Upstream's creative disk is a plain storage with no `LimitedStorage`
            // around it, so nothing ever refuses an insertion (`StorageImpl.insert`
            // answers the whole amount). A `u64` of room is how this port says
            // "no ceiling" without inventing one.
            DiskCapacity::Unlimited => u64::MAX,
        }
    }

    /// The saved spelling: the item count, or `0` for the creative disk's
    /// unlimited marker (upstream's `null` has no NBT form, and this port's
    /// component stores a number).
    pub fn saved(self) -> u64 {
        match self {
            DiskCapacity::Items(items) => items,
            DiskCapacity::Unlimited => 0,
        }
    }

    /// A saved spelling back into a capacity: `0` is the creative disk.
    pub fn from_saved(saved: u64) -> Self {
        if saved == 0 {
            DiskCapacity::Unlimited
        } else {
            DiskCapacity::Items(saved)
        }
    }

    /// This capacity within `limit`: a disk's item decides how much room it
    /// has, so a component claiming more is cut to it (a doctored or stale
    /// item cannot give a 1k disk a 64k room).
    pub fn clamp(self, limit: Self) -> Self {
        match (self, limit) {
            (DiskCapacity::Items(said), DiskCapacity::Items(item)) => {
                DiskCapacity::Items(said.min(item))
            }
            (DiskCapacity::Items(said), DiskCapacity::Unlimited) => DiskCapacity::Items(said),
            (DiskCapacity::Unlimited, DiskCapacity::Items(item)) => DiskCapacity::Items(item),
            (DiskCapacity::Unlimited, DiskCapacity::Unlimited) => DiskCapacity::Unlimited,
        }
    }

    /// The capacity as a readout: `"4096 items"`, or `"unlimited"`.
    pub fn label(self) -> String {
        match self {
            DiskCapacity::Items(items) => format!("{items} items"),
            DiskCapacity::Unlimited => "unlimited".to_owned(),
        }
    }
}

/// The capacity of the storage disk named by `item` (upstream's
/// `ItemStorageVariant`), `None` for an item that is not a storage disk.
pub fn disk_capacity(item: &str) -> Option<DiskCapacity> {
    if let Some(variant) = disk_variant(item) {
        return Some(variant.capacity);
    }
    // Upstream `ItemStorageVariant.CREATIVE` carries no capacity at all.
    (item == DISK_CREATIVE).then_some(DiskCapacity::Unlimited)
}

/// One storage variant (upstream's `ItemStorageVariant`): the disk item, the
/// storage part it is built from, and the room its item names. The creative
/// disk is not here — upstream gives it neither a capacity nor a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageVariant {
    /// The variant's own name, the spelling a recipe's `to` field uses (`"4k"`).
    pub name: &'static str,
    /// The disk item.
    pub disk: &'static str,
    /// The storage part the disk is built from — and what an upgrade returns.
    pub part: &'static str,
    /// The room the disk's item names.
    pub capacity: DiskCapacity,
}

/// The four finite storage variants, smallest first (upstream's
/// `ItemStorageVariant` declaration order).
pub const STORAGE_VARIANTS: [StorageVariant; 4] = [
    StorageVariant {
        name: "1k",
        disk: "refinedstorage:1k_storage_disk",
        part: "refinedstorage:1k_storage_part",
        capacity: DiskCapacity::Items(CAPACITY_1K),
    },
    StorageVariant {
        name: "4k",
        disk: "refinedstorage:4k_storage_disk",
        part: "refinedstorage:4k_storage_part",
        capacity: DiskCapacity::Items(CAPACITY_4K),
    },
    StorageVariant {
        name: "16k",
        disk: "refinedstorage:16k_storage_disk",
        part: "refinedstorage:16k_storage_part",
        capacity: DiskCapacity::Items(CAPACITY_16K),
    },
    StorageVariant {
        name: "64k",
        disk: "refinedstorage:64k_storage_disk",
        part: "refinedstorage:64k_storage_part",
        capacity: DiskCapacity::Items(CAPACITY_64K),
    },
];

/// The creative disk: the only variant with no capacity and no part.
pub const DISK_CREATIVE: &str = "refinedstorage:creative_storage_disk";

/// The finite variant a disk item is, `None` for anything else (the creative
/// disk included: it has no part and no capacity to upgrade into).
pub fn disk_variant(disk: &str) -> Option<StorageVariant> {
    STORAGE_VARIANTS
        .into_iter()
        .find(|variant| variant.disk == disk)
}

/// The disk item a recipe's `to` variant names (the creative disk included, so
/// a file naming it decodes; it is simply never a destination).
pub fn disk_of_variant(name: &str) -> Option<&'static str> {
    if name == "creative" {
        return Some(DISK_CREATIVE);
    }
    STORAGE_VARIANTS
        .into_iter()
        .find(|variant| variant.name == name)
        .map(|variant| variant.disk)
}

/// The storage part a disk item is built from, `None` for the creative disk and
/// for anything that is not a disk.
pub fn storage_part_of_disk(disk: &str) -> Option<&'static str> {
    disk_variant(disk).map(|variant| variant.part)
}

/// The disks an upgrade into `to_disk` accepts: the finite ones with less room
/// (upstream's `getValidSourceContainers`), empty for the creative disk, whose
/// capacity is `null`.
pub fn upgrade_sources(to_disk: &str) -> Vec<&'static str> {
    let Some(destination) = disk_variant(to_disk) else {
        return Vec::new();
    };
    STORAGE_VARIANTS
        .into_iter()
        .filter(|variant| variant.capacity.room() < destination.capacity.room())
        .map(|variant| variant.disk)
        .collect()
}

/// Where an upgrade grid's two ingredients sit: the source disk's cell and the
/// destination part's cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpgradeGrid {
    /// The cell holding the smaller disk.
    pub disk: usize,
    /// The cell holding the destination tier's storage part.
    pub part: usize,
}

/// The cells of a matching upgrade grid: exactly one source disk and exactly one
/// destination part, every other cell empty. `None` when the grid is not that
/// pair (a third item, two disks, the wrong tier's part, the creative disk).
pub fn upgrade_cells(cells: &[Option<&str>], to_disk: &str) -> Option<UpgradeGrid> {
    let destination = disk_variant(to_disk)?;
    let sources = upgrade_sources(to_disk);
    let mut disk = None;
    let mut part = None;
    for (slot, cell) in cells.iter().enumerate() {
        let Some(id) = cell else { continue };
        if sources.contains(id) {
            if disk.is_some() {
                return None;
            }
            disk = Some(slot);
        } else if *id == destination.part {
            if part.is_some() {
                return None;
            }
            part = Some(slot);
        } else {
            // A shapeless recipe of two ingredients accepts no third one.
            return None;
        }
    }
    Some(UpgradeGrid {
        disk: disk?,
        part: part?,
    })
}

/// `source`'s contents on the disk `to_disk` names, with the destination item's
/// room (upstream's `transferTo`: the new item decides the capacity, the
/// storage's contents are reused). `None` unless that disk is a bigger one.
pub fn upgraded_disk<T: Stored>(source: &Disk<T>, to_disk: &str) -> Option<Disk<T>> {
    let destination = disk_variant(to_disk)?;
    if destination.capacity.room() <= source.capacity().room() {
        return None;
    }
    let mut upgraded = Disk::new(destination.capacity.room());
    upgraded.set_entries(source.entries().to_vec());
    upgraded.set_times(source.times().to_vec());
    Some(upgraded)
}

/// The modification times saved beside a disk's stacks: one tick per
/// resource, the game time of its last change (upstream's `TrackedResource`
/// time, updated by its storage repository on every insert and extract).
///
/// The clock is not data: it is the game time the next change is stamped
/// with, set by the world-facing caller before it mutates a disk. Two
/// [`Times`] are equal when their recorded times are, whatever the clock
/// says, so a disk cloned into a tick and one read from its item compare
/// equal while they hold the same times.
#[derive(Clone, Debug, Default)]
pub struct Times {
    clock: u64,
    entries: Vec<(String, u64)>,
}

impl PartialEq for Times {
    fn eq(&self, other: &Self) -> bool {
        self.entries == other.entries
    }
}

impl Eq for Times {}

impl Times {
    /// The saved form: one time per resource, in the order recorded.
    pub fn entries(&self) -> &[(String, u64)] {
        &self.entries
    }

    /// A resource's last change, `0` when it has none (an old disk's
    /// component carries no times).
    pub fn time(&self, key: &str) -> u64 {
        self.entries
            .iter()
            .find(|(saved, _)| saved == key)
            .map_or(0, |(_, time)| *time)
    }

    /// The game time the next change is stamped with.
    pub fn set_clock(&mut self, tick: u64) {
        self.clock = tick;
    }

    /// Record a change of `key` at the clock.
    pub fn touch(&mut self, key: &str) {
        self.record(key, self.clock);
    }

    /// Record a saved time for `key`, keeping the later one (a resource can
    /// sit on several disks; upstream's composite answers the maximum).
    pub fn record(&mut self, key: &str, time: u64) {
        match self.entries.iter_mut().find(|(saved, _)| saved == key) {
            Some((_, saved)) => *saved = (*saved).max(time),
            None => self.entries.push((key.to_owned(), time)),
        }
    }

    /// Keep only the resources `kept` names.
    fn retain(&mut self, kept: impl Fn(&str) -> bool) {
        self.entries.retain(|(key, _)| kept(key));
    }
}

/// One storage disk's contents: at most `capacity` items over any number of
/// resources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disk<T> {
    capacity: DiskCapacity,
    entries: Vec<T>,
    /// The last change of each resource, saved beside the stacks.
    times: Times,
    /// The filter of the storage source this disk stands for (a storage
    /// block's saved one): nothing blocked by default, and it never travels
    /// with the disk's saved contents.
    filter: StorageFilter,
    /// The access mode of the storage source this disk stands for.
    access: AccessMode,
    /// Whether an ALLOW filter's excess is destroyed instead of refused.
    void_excess: bool,
    /// The insert priority (higher is filled first).
    insert_priority: i32,
    /// The extract priority (higher is emptied first).
    extract_priority: i32,
}

impl<T: Stored> Disk<T> {
    /// An empty disk with `capacity` items of room.
    pub fn new(capacity: u64) -> Self {
        Disk {
            capacity: DiskCapacity::Items(capacity),
            entries: Vec::new(),
            times: Times::default(),
            filter: StorageFilter::default(),
            access: AccessMode::default(),
            void_excess: false,
            insert_priority: 0,
            extract_priority: 0,
        }
    }

    /// An empty creative disk: no ceiling on what it stores.
    pub fn unlimited() -> Self {
        Disk {
            capacity: DiskCapacity::Unlimited,
            entries: Vec::new(),
            times: Times::default(),
            filter: StorageFilter::default(),
            access: AccessMode::default(),
            void_excess: false,
            insert_priority: 0,
            extract_priority: 0,
        }
    }

    /// An empty disk with a capacity as the block/disk item declares it. A
    /// storage block has no component that could doctor this: its tier names
    /// the capacity exactly (the creative tier is `Unlimited`).
    pub fn with_capacity(capacity: DiskCapacity) -> Self {
        Disk {
            capacity,
            entries: Vec::new(),
            times: Times::default(),
            filter: StorageFilter::default(),
            access: AccessMode::default(),
            void_excess: false,
            insert_priority: 0,
            extract_priority: 0,
        }
    }

    /// The disk's capacity.
    pub fn capacity(&self) -> DiskCapacity {
        self.capacity
    }

    /// The storage source's filter (a storage block's saved one). It is never
    /// saved with the disk's contents - it belongs to the block the disk stands
    /// for, not to the items the disk holds.
    pub fn with_filter(mut self, filter: StorageFilter) -> Self {
        self.filter = filter;
        self
    }

    /// The storage source's access mode.
    pub fn access(&self) -> AccessMode {
        self.access
    }

    /// The same disk under `access`.
    pub fn with_access(mut self, access: AccessMode) -> Self {
        self.access = access;
        self
    }

    /// Whether this storage voids an ALLOW filter's excess.
    pub fn void_excess(&self) -> bool {
        self.void_excess
    }

    /// The same disk with void excess set.
    pub fn with_void_excess(mut self, void_excess: bool) -> Self {
        self.void_excess = void_excess;
        self
    }

    /// The insert priority.
    pub fn insert_priority(&self) -> i32 {
        self.insert_priority
    }

    /// The extract priority.
    pub fn extract_priority(&self) -> i32 {
        self.extract_priority
    }

    /// The same disk under the two priorities.
    pub fn with_priority(mut self, insert: i32, extract: i32) -> Self {
        self.insert_priority = insert;
        self.extract_priority = extract;
        self
    }

    /// The same disk whose filter matches fuzzily (by item id) or exactly.
    pub fn with_fuzzy(mut self, fuzzy: bool) -> Self {
        self.filter = self.filter.with_fuzzy(fuzzy);
        self
    }

    /// Everything the disk holds, one entry per resource, in insertion order.
    pub fn entries(&self) -> &[T] {
        &self.entries
    }

    /// Replace the contents (a disk read back from its item component).
    pub fn set_entries(&mut self, entries: Vec<T>) {
        self.entries = entries;
        self.trim();
    }

    /// The saved modification times, beside the entries.
    pub fn times(&self) -> &[(String, u64)] {
        self.times.entries()
    }

    /// A resource's last change, `0` when it was never recorded.
    pub fn time(&self, key: &str) -> u64 {
        self.times.time(key)
    }

    /// Record saved modification times (a disk read back from its
    /// component). Times of resources the disk does not hold are dropped.
    pub fn set_times(&mut self, times: Vec<(String, u64)>) {
        for (key, time) in times {
            self.times.record(&key, time);
        }
        self.trim_times();
    }

    /// The game time the next change is stamped with.
    pub fn set_clock(&mut self, tick: u64) {
        self.times.set_clock(tick);
    }

    /// Drop the times of resources the entries no longer hold.
    fn trim_times(&mut self) {
        let entries = &self.entries;
        self.times
            .retain(|key| entries.iter().any(|entry| entry.key() == key));
    }

    /// The items the disk holds.
    pub fn total(&self) -> u64 {
        self.entries
            .iter()
            .map(|entry| u64::from(entry.count()))
            .sum()
    }

    /// The items the disk can still take.
    pub fn free(&self) -> u64 {
        self.capacity.room().saturating_sub(self.total())
    }

    /// How many of `key` the disk holds.
    #[allow(
        dead_code,
        reason = "the runtime tests read it; the grid aggregates instead"
    )]
    pub fn amount(&self, key: &str) -> u64 {
        self.entries
            .iter()
            .filter(|entry| entry.key() == key)
            .map(|entry| u64::from(entry.count()))
            .sum()
    }

    /// Put up to the disk's free space of `stack` in, answering how many items
    /// it took. The amount is a count, never a stack: a stack cannot hold zero
    /// items (`ItemStack::set_count(0)` is an error), so "nothing left over"
    /// has no stack form and must not be built.
    pub fn insert(&mut self, stack: T) -> u32 {
        let count = stack.count();
        if count == 0 {
            return 0;
        }
        let key = stack.key();
        let mut room = self.free();
        let mut left = count;
        let mut taken = 0;
        for entry in &mut self.entries {
            if left == 0 || room == 0 {
                break;
            }
            if entry.key() != key {
                continue;
            }
            let moved = room.min(u64::from(left));
            if moved > 0 {
                *entry = entry.with_count(entry.count() + moved as u32);
                left -= moved as u32;
                room -= moved;
                taken += moved as u32;
            }
        }
        if left > 0 && room > 0 && self.entries.len() < MAX_RESOURCES {
            let moved = room.min(u64::from(left)) as u32;
            self.entries.push(stack.with_count(moved));
            left -= moved;
            taken += moved;
        }
        debug_assert_eq!(taken + left, count, "every item was taken or is left");
        if taken > 0 {
            self.times.touch(&key);
        }
        taken
    }

    /// Take up to `want` of `key`, answering the stack taken (none when the
    /// disk does not hold it).
    pub fn extract(&mut self, key: &str, want: u32) -> Option<T> {
        let mut taken: Option<T> = None;
        let mut left = want;
        let mut index = 0;
        while index < self.entries.len() && left > 0 {
            if self.entries[index].key() == key {
                let have = self.entries[index].count();
                let moved = have.min(left);
                let entry = self.entries[index].clone();
                taken = Some(match taken {
                    Some(previous) => previous.with_count(previous.count() + moved),
                    None => entry.with_count(moved),
                });
                left -= moved;
                if moved == have {
                    self.entries.remove(index);
                    continue;
                }
                self.entries[index] = self.entries[index].with_count(have - moved);
            }
            index += 1;
        }
        if taken.is_some() {
            self.times.touch(key);
            self.trim_times();
        }
        taken
    }

    /// Empty the disk, answering what it held.
    #[allow(
        dead_code,
        reason = "the port's API; slice 1 empties a disk only by taking items"
    )]
    pub fn drain(&mut self) -> Vec<T> {
        self.times = Times::default();
        std::mem::take(&mut self.entries)
    }

    /// Drop empty entries and merge entries of one resource; keep capacity.
    fn trim(&mut self) {
        let mut merged: Vec<T> = Vec::new();
        for entry in std::mem::take(&mut self.entries) {
            if entry.count() == 0 {
                continue;
            }
            let key = entry.key();
            match merged.iter_mut().find(|kept| kept.key() == key) {
                Some(kept) => *kept = kept.with_count(kept.count().saturating_add(entry.count())),
                None => merged.push(entry),
            }
        }
        let mut room = self.capacity.room();
        merged.retain_mut(|entry| {
            let kept = u64::from(entry.count()).min(room);
            *entry = entry.with_count(kept as u32);
            room -= kept;
            kept > 0
        });
        self.entries = merged;
        self.trim_times();
    }
}

/// Insert into the first disk that can take the whole stack, answering what it
/// could not take (`None` when it took every item). A disk takes a whole stack
/// or nothing, so a network never spreads one stack over two disks (upstream
/// inserts into one storage at a time). The walk follows the insert priorities
/// and each disk's access mode, and an ALLOW filter's void excess destroys what
/// its storage cannot hold.
pub fn insert<T: Stored>(disks: &mut [Disk<T>], stack: T) -> Option<T> {
    let count = stack.count();
    if count == 0 {
        return None;
    }
    let key = stack.key();
    for index in insert_order(disks) {
        let disk = &mut disks[index];
        if !disk.access.allows_insert() || !disk.filter.allows(&key) {
            continue;
        }
        if disk.has_room(&key, count) {
            let taken = disk.insert(stack.clone());
            return (taken < count).then(|| stack.with_count(count - taken));
        }
        // Upstream's void excess (`AbstractConfiguredProxyStorage`): under an
        // ALLOW filter, what this storage cannot hold is destroyed instead of
        // reported back, and the composite stops at this storage.
        if disk.voids_excess() {
            let _ = disk.insert(stack.clone());
            return None;
        }
    }
    Some(stack)
}

/// The order insertion walks: the highest insert priority first, the slice's
/// own order among equals. It is an index order, never a re-sort of the slice:
/// every disk list is paired with another slice (the write-back segments), so
/// positions must not move.
fn insert_order<T>(disks: &[Disk<T>]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..disks.len()).collect();
    order.sort_by_key(|&index| std::cmp::Reverse(disks[index].insert_priority));
    order
}

/// The order extraction walks: the highest extract priority first.
fn extract_order<T>(disks: &[Disk<T>]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..disks.len()).collect();
    order.sort_by_key(|&index| std::cmp::Reverse(disks[index].extract_priority));
    order
}

impl<T: Stored> Disk<T> {
    /// Whether the disk can hold `count` more of `key`: enough room, and it
    /// already does or can start tracking the resource (one entry per disk
    /// resource, so a disk that holds `MAX_RESOURCES` resources does not accept
    /// another).
    fn has_room(&self, key: &str, count: u32) -> bool {
        self.free() >= u64::from(count) && self.fits(key)
    }

    /// Whether the disk can hold more of `key`: it already does or has room for
    /// a new resource.
    fn fits(&self, key: &str) -> bool {
        self.entries.iter().any(|entry| entry.key() == key) || self.entries.len() < MAX_RESOURCES
    }

    /// Upstream's void-excess rule: only an ALLOW filter's excess is destroyed.
    fn voids_excess(&self) -> bool {
        self.void_excess && self.filter.mode() == StorageFilterMode::Allow
    }
}

/// The most distinct resources one disk tracks (it mirrors the number of
/// entries a menu can show, and keeps a disk's item component small).
pub const MAX_RESOURCES: usize = 256;

/// Take up to `want` of `key` from the disks, answering the stack taken. The
/// walk follows the extract priorities and each disk's access mode.
pub fn extract<T: Stored>(disks: &mut [Disk<T>], key: &str, want: u32) -> Option<T> {
    let mut left = want;
    let mut taken: Option<T> = None;
    for index in extract_order(disks) {
        if left == 0 {
            break;
        }
        let disk = &mut disks[index];
        if !disk.access.allows_extract() {
            continue;
        }
        if let Some(part) = disk.extract(key, left) {
            left -= part.count();
            taken = Some(match taken {
                Some(previous) => previous.with_count(previous.count() + part.count()),
                None => part,
            });
        }
    }
    taken
}

/// How many of `key` the disks hold together.
#[allow(
    dead_code,
    reason = "the runtime tests read it; `info` sums the disks instead"
)]
pub fn amount<T: Stored>(disks: &[Disk<T>], key: &str) -> u64 {
    disks.iter().map(|disk| disk.amount(key)).sum()
}

/// Every resource the disks hold, one entry per resource with its full total.
pub fn aggregate<T: Stored>(disks: &[Disk<T>]) -> Vec<T> {
    let mut out: Vec<T> = Vec::new();
    for disk in disks {
        for entry in disk.entries() {
            let key = entry.key();
            match out.iter_mut().find(|kept| kept.key() == key) {
                Some(kept) => *kept = kept.with_count(kept.count().saturating_add(entry.count())),
                None => out.push(entry.clone()),
            }
        }
    }
    out
}

/// The comparator signal a set of storages gives from its fullness, as
/// vanilla scales a container (`AbstractContainerMenu.getRedstoneSignalFromContainer`):
/// nothing stored reads 0, a full storage reads 15, and anything between is
/// `1 + floor(stored / capacity * 14)` - so a half-full disk reads 8.
///
/// The storages are summed before the scaling (a full 1k disk beside an empty
/// 4k one is 1,024 of 5,120, not the average of two readings). A storage with
/// no ceiling (the creative disk, or an external inventory whose size is not
/// modelled) reads 15 always: it never refuses an item, so it is never the
/// reason a comparator reads low. A saved component can hold more than the
/// capacity says (a data merge, before the disk cuts it on the next insert);
/// that clamps to 15 rather than wrapping.
#[must_use]
pub fn fullness_signal<T: Stored>(disks: &[Disk<T>]) -> u32 {
    let mut stored: u128 = 0;
    let mut capacity: u128 = 0;
    for disk in disks {
        match disk.capacity() {
            DiskCapacity::Unlimited => return 15,
            DiskCapacity::Items(items) => {
                stored += u128::from(disk.total());
                capacity += u128::from(items);
            }
        }
    }
    if stored == 0 {
        return 0;
    }
    if capacity == 0 {
        return 15;
    }
    1 + (stored * 14 / capacity).min(14) as u32
}

/// The inventory an external storage exposes as one network storage.
///
/// The port reads the faced container live on every tick (upstream's
/// `ExternalStorageNetworkNode` watches its source for changes), so the pure
/// model only has to say that the whole inventory is one storage with no
/// ceiling, and that a block facing nothing contributes no resources.
#[derive(Clone, Debug, PartialEq)]
pub struct External<T> {
    disk: Disk<T>,
}

impl<T: Stored> External<T> {
    /// Build the exposed storage from the occupied slots of the faced
    /// container. Two slots of one resource are one entry, as on a disk.
    pub fn of(entries: impl IntoIterator<Item = T>) -> Self {
        let mut disk = Disk::unlimited();
        // `set_entries` trims: empty slots are dropped and two slots of one
        // resource become one entry, exactly what a grid's view needs.
        disk.set_entries(entries.into_iter().collect());
        Self { disk }
    }

    /// The storage as the network's insert/extract/view functions take it.
    pub fn disk(&self) -> &Disk<T> {
        &self.disk
    }

    /// How many distinct resources the faced inventory exposes.
    pub fn resources(&self) -> usize {
        self.disk.entries().len()
    }
}

/// One slot's transfer in an interface work tick (upstream
/// `InterfaceNetworkNode.updateSlot`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InterfaceStep {
    /// Nothing moves: both the filter and the buffer slot are empty, or the
    /// buffer already holds the requested amount.
    Nothing,
    /// Take `amount` of `key` from the network into the buffer slot.
    Extract { key: String, amount: u32 },
    /// Put `amount` of `key` from the buffer slot back into the network.
    Return { key: String, amount: u32 },
}

/// What one interface slot does in a work tick. `want` is the filter entry's
/// resource (`None` for an unconfigured slot), `exported` is what the buffer slot
/// currently holds, `available` is how much of `want` the network holds, and
/// `quota` is the item interface export limit (64 for items).
///
/// Upstream's `InterfaceNetworkNode.updateSlot`: fill the buffer up to the
/// requested amount (capped by the quota), return what the filter no longer
/// wants, and insert what an external block put into an unconfigured slot.
pub fn interface_plan(
    want: Option<&str>,
    exported: Option<(&str, u32)>,
    available: u32,
    quota: u32,
) -> InterfaceStep {
    match (want, exported) {
        (None, None) => InterfaceStep::Nothing,
        (None, Some((key, amount))) => InterfaceStep::Return {
            key: key.to_owned(),
            amount,
        },
        (Some(want), None) => {
            let amount = quota.min(available);
            if amount == 0 {
                InterfaceStep::Nothing
            } else {
                InterfaceStep::Extract {
                    key: want.to_owned(),
                    amount,
                }
            }
        }
        (Some(want), Some((key, held))) if key != want => InterfaceStep::Return {
            key: key.to_owned(),
            amount: held,
        },
        (Some(want), Some((_, held))) => {
            let amount = quota.saturating_sub(held).min(available);
            if amount == 0 {
                InterfaceStep::Nothing
            } else {
                InterfaceStep::Extract {
                    key: want.to_owned(),
                    amount,
                }
            }
        }
    }
}

/// Whether a resource's key matches a grid search: a case-insensitive
/// substring of the item id (`minecraft:diamond` matches `diamond`, `MI`,
/// `minecraft`).
pub fn matches(key: &str, search: &str) -> bool {
    let search = search.trim().to_ascii_lowercase();
    search.is_empty() || key.to_ascii_lowercase().contains(&search)
}

/// One comparison a count term carries (`>5`, `>=5`, `<5`, `<=5`, `=5`;
/// upstream's unary count filter).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountOp {
    /// More than the wanted amount (`>`).
    More,
    /// At least the wanted amount (`>=`).
    AtLeast,
    /// Fewer than the wanted amount (`<`).
    Less,
    /// At most the wanted amount (`<=`).
    AtMost,
    /// Exactly the wanted amount (`=`).
    Exactly,
}

impl CountOp {
    fn holds(self, actual: u32, wanted: u32) -> bool {
        match self {
            CountOp::More => actual > wanted,
            CountOp::AtLeast => actual >= wanted,
            CountOp::Less => actual < wanted,
            CountOp::AtMost => actual <= wanted,
            CountOp::Exactly => actual == wanted,
        }
    }
}

/// A parsed grid search query (upstream `GridQueryParser`): a boolean query
/// over a resource's id, its aggregated amount and its item tags.
///
/// The language is upstream's: literals are case-insensitive substrings,
/// adjacent terms are an implicit AND, `&&` binds tighter than `||`, `!`
/// negates, `@mod` names the mod, `#tag` a tag, `>n`/`>=n`/`<n`/`<=n`/`=n` the
/// amount, quotes keep a whole literal, and parentheses group. `$tooltip` is
/// parsed but never matches: no server-side tooltip source exists at this pin
/// (`blocked(no-server-tooltip)`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    node: Option<Expr>,
}

/// The parsed shape of a query.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Expr {
    Literal(String),
    Mod(String),
    Tag(String),
    Tooltip(String),
    Count(CountOp, u32),
    Not(Box<Expr>),
    And(Vec<Expr>),
    Or(Vec<Expr>),
}

impl Expr {
    fn matches(&self, key: &str, amount: u32, tag_names: &impl Fn(&str) -> Vec<String>) -> bool {
        match self {
            Expr::Literal(text) => matches(key, text),
            Expr::Mod(text) => matches(key.split(':').next().unwrap_or(key), text),
            // Upstream's attribute match is a substring of every tag name, not
            // an exact membership (`#water` matches `underwater`).
            Expr::Tag(text) => tag_names(key).iter().any(|name| matches(name, text)),
            // No server-side tooltip source at this pin.
            Expr::Tooltip(_) => false,
            Expr::Count(op, wanted) => op.holds(amount, *wanted),
            Expr::Not(inner) => !inner.matches(key, amount, tag_names),
            Expr::And(nodes) => nodes
                .iter()
                .all(|node| node.matches(key, amount, tag_names)),
            Expr::Or(nodes) => nodes
                .iter()
                .any(|node| node.matches(key, amount, tag_names)),
        }
    }
}

impl Query {
    /// Parses upstream's grid query language. An empty query lists everything;
    /// text the language does not name stays a literal (upstream refuses it).
    pub fn parse(text: &str) -> Self {
        Query {
            node: Parser {
                tokens: tokens(text),
                at: 0,
            }
            .expression(),
        }
    }

    /// Whether a resource matches: `key` is its id, `amount` its network
    /// total, and `tag_names` answers the names of the item tags it is in.
    pub fn matches(&self, key: &str, amount: u32, tag_names: impl Fn(&str) -> Vec<String>) -> bool {
        match &self.node {
            None => true,
            Some(node) => node.matches(key, amount, &tag_names),
        }
    }
}

/// One lexed query token (upstream's `TokenType` set).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Word(String),
    Quoted(String),
    Number(u32),
    Op(Op),
    And,
    Or,
    Open,
    Close,
}

/// A one-character (or two-character) operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Not,
    At,
    Hash,
    Dollar,
    More,
    AtLeast,
    Less,
    AtMost,
    Exactly,
}

impl Op {
    fn text(self) -> &'static str {
        match self {
            Op::Not => "!",
            Op::At => "@",
            Op::Hash => "#",
            Op::Dollar => "$",
            Op::More => ">",
            Op::AtLeast => ">=",
            Op::Less => "<",
            Op::AtMost => "<=",
            Op::Exactly => "=",
        }
    }
}

/// Whether a character is part of a bare word. Upstream allows letters,
/// digits, `_` and `/`; this port also takes `:`, `.` and `-` so a full id
/// (`minecraft:gold_ingot`) is one literal instead of a lexer error.
fn is_word_char(character: char) -> bool {
    character == '_'
        || character == '/'
        || character == ':'
        || character == '.'
        || character == '-'
        || character.is_alphanumeric()
}

/// Splits a query into tokens (upstream's `Lexer`).
fn tokens(text: &str) -> Vec<Token> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let current = chars[at];
        match current {
            ' ' | '\t' | '\r' | '\n' => at += 1,
            '"' => {
                at += 1;
                let start = at;
                while at < chars.len() && chars[at] != '"' {
                    at += 1;
                }
                tokens.push(Token::Quoted(chars[start..at].iter().collect()));
                if at < chars.len() {
                    at += 1;
                }
            }
            '(' => {
                tokens.push(Token::Open);
                at += 1;
            }
            ')' => {
                tokens.push(Token::Close);
                at += 1;
            }
            '&' if chars.get(at + 1) == Some(&'&') => {
                tokens.push(Token::And);
                at += 2;
            }
            '|' if chars.get(at + 1) == Some(&'|') => {
                tokens.push(Token::Or);
                at += 2;
            }
            '!' => {
                tokens.push(Token::Op(Op::Not));
                at += 1;
            }
            '@' => {
                tokens.push(Token::Op(Op::At));
                at += 1;
            }
            '#' => {
                tokens.push(Token::Op(Op::Hash));
                at += 1;
            }
            '$' => {
                tokens.push(Token::Op(Op::Dollar));
                at += 1;
            }
            '>' => {
                if chars.get(at + 1) == Some(&'=') {
                    tokens.push(Token::Op(Op::AtLeast));
                    at += 2;
                } else {
                    tokens.push(Token::Op(Op::More));
                    at += 1;
                }
            }
            '<' => {
                if chars.get(at + 1) == Some(&'=') {
                    tokens.push(Token::Op(Op::AtMost));
                    at += 2;
                } else {
                    tokens.push(Token::Op(Op::Less));
                    at += 1;
                }
            }
            '=' => {
                tokens.push(Token::Op(Op::Exactly));
                at += 1;
            }
            character if character.is_ascii_digit() => {
                let start = at;
                while at < chars.len() && chars[at].is_ascii_digit() {
                    at += 1;
                }
                if at < chars.len() && is_word_char(chars[at]) {
                    // A number running into an identifier is one word
                    // (`1k_storage_disk`), as upstream's lexer decides it.
                    while at < chars.len() && is_word_char(chars[at]) {
                        at += 1;
                    }
                    tokens.push(Token::Word(chars[start..at].iter().collect()));
                } else {
                    let digits: String = chars[start..at].iter().collect();
                    match digits.parse() {
                        Ok(number) => tokens.push(Token::Number(number)),
                        Err(_) => tokens.push(Token::Word(digits)),
                    }
                }
            }
            character if is_word_char(character) => {
                let start = at;
                while at < chars.len() && is_word_char(chars[at]) {
                    at += 1;
                }
                tokens.push(Token::Word(chars[start..at].iter().collect()));
            }
            character => {
                // An unmapped character is kept as its own literal.
                tokens.push(Token::Word(character.to_string()));
                at += 1;
            }
        }
    }
    tokens
}

/// A recursive-descent parser over the tokens: `||` is the loosest operator,
/// `&&` and adjacency bind tighter, and a unary operator binds tightest
/// (upstream's `Parser` with its operator precedence mappings).
struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn starts_term(token: &Token) -> bool {
        matches!(
            token,
            Token::Word(_) | Token::Quoted(_) | Token::Number(_) | Token::Op(_) | Token::Open
        )
    }

    fn expression(&mut self) -> Option<Expr> {
        let mut branches = vec![self.conjunction()?];
        while self.peek() == Some(&Token::Or) {
            self.at += 1;
            if let Some(branch) = self.conjunction() {
                branches.push(branch);
            }
        }
        Some(if branches.len() == 1 {
            branches.remove(0)
        } else {
            Expr::Or(branches)
        })
    }

    fn conjunction(&mut self) -> Option<Expr> {
        let mut terms = vec![self.term()?];
        loop {
            match self.peek() {
                Some(Token::And) => self.at += 1,
                Some(token) if Self::starts_term(token) => {}
                _ => break,
            }
            if let Some(term) = self.term() {
                terms.push(term);
            }
        }
        Some(if terms.len() == 1 {
            terms.remove(0)
        } else {
            Expr::And(terms)
        })
    }

    fn term(&mut self) -> Option<Expr> {
        match self.peek()?.clone() {
            Token::Op(Op::Not) => {
                self.at += 1;
                Some(match self.term() {
                    Some(inner) => Expr::Not(Box::new(inner)),
                    None => Expr::Literal(Op::Not.text().to_owned()),
                })
            }
            Token::Op(op @ (Op::At | Op::Hash | Op::Dollar)) => {
                self.at += 1;
                match self.peek() {
                    Some(Token::Word(text)) | Some(Token::Quoted(text)) => {
                        let text = text.clone();
                        self.at += 1;
                        Some(match op {
                            Op::At => Expr::Mod(text),
                            Op::Hash => Expr::Tag(text),
                            _ => Expr::Tooltip(text),
                        })
                    }
                    _ => Some(Expr::Literal(op.text().to_owned())),
                }
            }
            Token::Op(op @ (Op::More | Op::AtLeast | Op::Less | Op::AtMost | Op::Exactly)) => {
                self.at += 1;
                match self.peek() {
                    Some(Token::Number(wanted)) => {
                        let wanted = *wanted;
                        self.at += 1;
                        let comparison = match op {
                            Op::More => CountOp::More,
                            Op::AtLeast => CountOp::AtLeast,
                            Op::Less => CountOp::Less,
                            Op::AtMost => CountOp::AtMost,
                            _ => CountOp::Exactly,
                        };
                        Some(Expr::Count(comparison, wanted))
                    }
                    _ => Some(Expr::Literal(op.text().to_owned())),
                }
            }
            Token::Open => {
                self.at += 1;
                let inner = self.expression();
                if self.peek() == Some(&Token::Close) {
                    self.at += 1;
                }
                inner
            }
            Token::Word(text) | Token::Quoted(text) => {
                self.at += 1;
                Some(Expr::Literal(text))
            }
            Token::Number(number) => {
                self.at += 1;
                Some(Expr::Literal(number.to_string()))
            }
            Token::Close | Token::And | Token::Or => None,
        }
    }
}

/// The grid's view of the network: one entry per matching resource, sorted by
/// amount ascending and then by identity (upstream's default grid sorting is
/// quantity, ascending), each entry capped to one stack so it fits a menu
/// slot. `max_stack` says how many items one stack of a resource holds in
/// this game (64, 16, 1...).
pub fn view<T: Stored>(
    disks: &[Disk<T>],
    search: &str,
    slots: usize,
    max_stack: impl Fn(&T) -> u32,
) -> Vec<T> {
    view_with(disks, &[], search, slots, max_stack, |_| Vec::new())
}

/// The grid's view of the network once other grids' promises are set aside:
/// [`view`] minus what another grid already shows its players.
///
/// Every grid exposes the *same* network through real menu slots, so without
/// this two grids both show the last ten diamonds and both players take them.
/// A grid passes the stacks the other open grids are showing; the total shown
/// across grids therefore never exceeds what the disks hold.
///
/// `tag_names` answers, for a resource key, the names of the item tags it is
/// in; the search's `#tag` terms are matched against them (the game half of
/// the query, `runtime::Query`).
pub fn view_with<T: Stored>(
    disks: &[Disk<T>],
    held: &[(String, u32)],
    search: &str,
    slots: usize,
    max_stack: impl Fn(&T) -> u32,
    tag_names: impl Fn(&str) -> Vec<String>,
) -> Vec<T> {
    view_sorted_with(
        disks,
        held,
        search,
        SortOrder::default(),
        slots,
        max_stack,
        tag_names,
    )
}

/// [`view_with`] in a chosen order: the grid's sort setting, which
/// `/refinedstorage grid <pos> sort <field> [direction]` writes (upstream's
/// sorting-type and sorting-direction side buttons, which the pin's mod screen
/// has no widget for).
pub fn view_sorted_with<T: Stored>(
    disks: &[Disk<T>],
    held: &[(String, u32)],
    search: &str,
    order: SortOrder,
    slots: usize,
    max_stack: impl Fn(&T) -> u32,
    tag_names: impl Fn(&str) -> Vec<String>,
) -> Vec<T> {
    view_paged_with(
        disks,
        held,
        search,
        order,
        GridView::default(),
        Page::FIRST,
        slots,
        max_stack,
        tag_names,
    )
    .entries
}

/// One page of a grid's view, and the size of the whole view it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PagedView<T> {
    /// The entries this page shows, each capped to one stack.
    pub entries: Vec<T>,
    /// How many entries the whole view has, paged or not.
    pub total: usize,
}

/// [`view_sorted_with`] on one page: the window [`Page`] covers, and the
/// view's total so the caller can print the page count and refuse a page past
/// the end.
#[expect(
    clippy::too_many_arguments,
    reason = "the view's parameters are view_sorted_with's plus the view type and the page; grouping them would redesign an API every grid view already calls"
)]
pub fn view_paged_with<T: Stored>(
    disks: &[Disk<T>],
    held: &[(String, u32)],
    search: &str,
    order: SortOrder,
    grid: GridView,
    page: Page,
    slots: usize,
    max_stack: impl Fn(&T) -> u32,
    tag_names: impl Fn(&str) -> Vec<String>,
) -> PagedView<T> {
    let query = Query::parse(search);
    let modified = aggregate_times(disks);
    let mut entries: Vec<(T, u64)> = aggregate(disks)
        .into_iter()
        .filter(|entry| query.matches(&entry.key(), entry.count(), &tag_names))
        .filter(|entry| grid.accepts(AUTOCRAFTABLE.contains(&entry.key().as_str())))
        .filter_map(|entry| {
            let promised: u32 = held
                .iter()
                .filter(|(key, _)| *key == entry.key())
                .map(|(_, count)| *count)
                .sum();
            let left = entry.count().saturating_sub(promised);
            (left > 0).then(|| {
                let time = modified_of(&modified, &entry.key());
                (entry.with_count(left), time)
            })
        })
        .collect();
    entries.sort_by(|(a, a_time), (b, b_time)| order.compare(a, b, *a_time, *b_time));
    let total = entries.len();
    let entries: Vec<T> = entries[page.window(total, slots)]
        .iter()
        .map(|(entry, _)| {
            let cap = max_stack(entry).max(1);
            entry.with_count(entry.count().min(cap))
        })
        .collect();
    PagedView { entries, total }
}

/// Every resource's latest modification time across the disks: upstream's
/// `CompositeStorageImpl.findTrackedResourceByActorType` answers the maximum
/// of its sources.
pub fn aggregate_times<T: Stored>(disks: &[Disk<T>]) -> Vec<(String, u64)> {
    let mut out: Vec<(String, u64)> = Vec::new();
    for disk in disks {
        for (key, time) in disk.times() {
            match out.iter_mut().find(|(saved, _)| saved == key) {
                Some((_, saved)) => *saved = (*saved).max(*time),
                None => out.push((key.clone(), *time)),
            }
        }
    }
    out
}

/// A resource's time in [`aggregate_times`]' answer, `0` when it has none.
fn modified_of(times: &[(String, u64)], key: &str) -> u64 {
    times
        .iter()
        .find(|(saved, _)| saved == key)
        .map_or(0, |(_, time)| *time)
}

/// The field a grid orders its view by (upstream `GridSortingTypes`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortField {
    /// How many of the resource the network holds (upstream's default).
    #[default]
    Quantity,
    /// The resource's own name.
    Name,
    /// The resource id.
    Id,
    /// When the resource last changed on the network (upstream's fourth
    /// field, read from its tracked-resource times).
    LastModified,
}

/// Which way a grid orders its view (upstream's `SortingDirection`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortDirection {
    /// Smallest/first name first (upstream's default).
    #[default]
    Ascending,
    /// The reverse.
    Descending,
}

/// A grid's ordering: the field and the direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SortOrder {
    /// What the view is ordered by.
    pub field: SortField,
    /// Which way.
    pub direction: SortDirection,
}

/// Why a `sort` command line is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SortError {
    /// No such sort field.
    UnknownField(String),
    /// No such direction.
    UnknownDirection(String),
}

impl SortField {
    /// The field a command word names, `None` for an unknown one.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "quantity" => Some(SortField::Quantity),
            "name" => Some(SortField::Name),
            "id" => Some(SortField::Id),
            "last_modified" | "lastmodified" => Some(SortField::LastModified),
            _ => None,
        }
    }

    /// The word the command and the readout use.
    pub fn as_str(self) -> &'static str {
        match self {
            SortField::Quantity => "quantity",
            SortField::Name => "name",
            SortField::Id => "id",
            SortField::LastModified => "last_modified",
        }
    }
}

impl SortDirection {
    /// The direction a command word names, `None` for an unknown one.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "asc" | "ascending" => Some(SortDirection::Ascending),
            "desc" | "descending" => Some(SortDirection::Descending),
            _ => None,
        }
    }

    /// The word the readout uses.
    pub fn as_str(self) -> &'static str {
        match self {
            SortDirection::Ascending => "ascending",
            SortDirection::Descending => "descending",
        }
    }
}

/// The name a resource sorts by under [`SortField::Name`]: the path of its id
/// (`gold_ingot` for `minecraft:gold_ingot`). Upstream compares the localized
/// display name; the pure model has no names, so the id's own name is the
/// closest honest key (a recorded deviation).
fn sort_name(key: &str) -> &str {
    key.split_once(':').map_or(key, |(_, path)| path)
}

impl SortOrder {
    /// The order a command line names: `<field> [direction]`. The direction
    /// is ascending when it is omitted, except for last-modified, whose
    /// useful order is the newest change first (upstream's direction button
    /// toggles it; the command spells it).
    pub fn parse(field: &str, direction: Option<&str>) -> Result<Self, SortError> {
        let field =
            SortField::from_name(field).ok_or_else(|| SortError::UnknownField(field.to_owned()))?;
        let direction = match direction {
            None if field == SortField::LastModified => SortDirection::Descending,
            None => SortDirection::Ascending,
            Some(name) => SortDirection::from_name(name)
                .ok_or_else(|| SortError::UnknownDirection(name.to_owned()))?,
        };
        Ok(SortOrder { field, direction })
    }

    /// The order's comparison of two view entries: the chosen field, the id as
    /// the tie-break, and the direction over both (upstream reverses its whole
    /// comparator). `a_time`/`b_time` are the entries' modification times,
    /// which only last-modified reads.
    fn compare<T: Stored>(self, a: &T, b: &T, a_time: u64, b_time: u64) -> std::cmp::Ordering {
        let primary = match self.field {
            SortField::Quantity => a.count().cmp(&b.count()),
            SortField::Name => sort_name(&a.key()).cmp(sort_name(&b.key())),
            SortField::Id => a.key().cmp(&b.key()),
            SortField::LastModified => a_time.cmp(&b_time),
        };
        let ordered = primary.then_with(|| a.key().cmp(&b.key()));
        match self.direction {
            SortDirection::Ascending => ordered,
            SortDirection::Descending => ordered.reverse(),
        }
    }

    /// The readout: `quantity ascending`.
    pub fn label(self) -> String {
        format!("{} {}", self.field.as_str(), self.direction.as_str())
    }
}

/// The grid's view type (upstream `GridViewType`): which resources the
/// 54-slot view lists. Upstream draws it as a side button; the pin's mod
/// screen has no widget for one, so `/refinedstorage grid <pos> view` is the
/// route, as for the sort order and the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewType {
    /// Everything on the network.
    #[default]
    All,
    /// Everything autocrafting cannot make (upstream's `NON_AUTOCRAFTABLE`).
    NonAutocraftable,
    /// Only what autocrafting can make (upstream's `AUTOCRAFTABLE`).
    Autocraftable,
}

impl ViewType {
    /// The view a command word names. `craftable`/`autocraftable` name the
    /// view that needs an autocrafting system, which this port does not ship
    /// (`blocked(no-autocrafting-system)`), so it is refused rather than
    /// stored as a view that could only ever be empty.
    pub fn from_name(name: &str) -> Result<Self, ViewError> {
        match name {
            "all" => Ok(ViewType::All),
            "storable" | "non_autocraftable" => Ok(ViewType::NonAutocraftable),
            "craftable" | "autocraftable" => Err(ViewError::NoAutocraftingSystem),
            other => Err(ViewError::UnknownView(other.to_owned())),
        }
    }

    /// The word the command and the readout use.
    pub fn as_str(self) -> &'static str {
        match self {
            ViewType::All => "all",
            ViewType::NonAutocraftable => "storable",
            ViewType::Autocraftable => "craftable",
        }
    }

    /// Upstream's `GridViewType.accepts`: whether a resource with this
    /// autocraftable flag is listed under this view.
    pub fn accepts(self, autocraftable: bool) -> bool {
        match self {
            ViewType::All => true,
            ViewType::NonAutocraftable => !autocraftable,
            ViewType::Autocraftable => autocraftable,
        }
    }
}

/// The grid's autocraftable filter (upstream's filter toggle beside the view
/// type): `On` lists only what autocrafting can make.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutocraftableFilter {
    /// List everything (the only state this port can prove).
    #[default]
    Off,
    /// List only autocraftable resources; the command refuses it, because
    /// this port ships no pattern and no crafting queue.
    On,
}

impl AutocraftableFilter {
    /// The filter a command line names: `[autocraftable] <on|off>`. `on` is
    /// refused naming the missing autocrafting system.
    pub fn parse(name: Option<&str>, value: &str) -> Result<Self, ViewError> {
        if let Some(name) = name
            && name != "autocraftable"
        {
            return Err(ViewError::UnknownFilter(name.to_owned()));
        }
        match value {
            "off" => Ok(AutocraftableFilter::Off),
            "on" => Err(ViewError::NoAutocraftingSystem),
            other => Err(ViewError::UnknownFilterValue(other.to_owned())),
        }
    }

    /// The word the readout uses.
    pub fn as_str(self) -> &'static str {
        match self {
            AutocraftableFilter::Off => "off",
            AutocraftableFilter::On => "on",
        }
    }

    /// Whether a resource with this autocraftable flag is listed: off takes
    /// everything, on takes only what autocrafting can make.
    pub fn accepts(self, autocraftable: bool) -> bool {
        match self {
            AutocraftableFilter::Off => true,
            AutocraftableFilter::On => autocraftable,
        }
    }
}

/// A grid's view settings: its view type and autocraftable filter, upstream's
/// two side-button settings as one per-grid record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridView {
    /// Which resources the view lists by craftability.
    pub view: ViewType,
    /// Whether to list only what autocrafting can make.
    pub filter: AutocraftableFilter,
}

impl GridView {
    /// Whether a resource with this autocraftable flag is listed: upstream's
    /// `andFilter` over both settings.
    pub fn accepts(self, autocraftable: bool) -> bool {
        self.view.accepts(autocraftable) && self.filter.accepts(autocraftable)
    }

    /// The readout: `view all, filter off`.
    pub fn label(self) -> String {
        format!(
            "view {}, filter {}",
            self.view.as_str(),
            self.filter.as_str()
        )
    }
}

/// Why a `view` or `filter` command line is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewError {
    /// No such view name.
    UnknownView(String),
    /// No such filter name.
    UnknownFilter(String),
    /// No such filter value.
    UnknownFilterValue(String),
    /// The craftable view or the autocraftable filter needs an autocrafting
    /// system, which this port does not ship
    /// (`blocked(no-autocrafting-system)`).
    NoAutocraftingSystem,
}

/// The resources autocrafting can make: none, because this port ships no
/// pattern and no crafting queue (`blocked(no-autocrafting-system)`). The
/// view type and the autocraftable filter read this list; an autocrafting
/// system fills it.
pub const AUTOCRAFTABLE: &[&str] = &[];

/// A grid's page: which window of `slots` entries of its sorted view it
/// shows. Upstream scrolls its view with a scrollbar widget; the pin's mod
/// screen has no widget to draw one, so `/refinedstorage grid <pos> page <n>`
/// moves the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Page(usize);

impl Page {
    /// The first page, which every view has.
    pub const FIRST: Page = Page(0);

    /// The page a command word names, already parsed as a number.
    pub fn new(index: usize) -> Self {
        Page(index)
    }

    /// How many pages a view of `total` entries has: at least one, so an empty
    /// grid still shows a page and a refusal never says "0 pages".
    pub fn count(total: usize, slots: usize) -> usize {
        if slots == 0 {
            return 1;
        }
        total.div_ceil(slots).max(1)
    }

    /// The half-open window of the view this page shows: `slots` entries from
    /// `page * slots`, clipped to the view.
    pub fn window(self, total: usize, slots: usize) -> std::ops::Range<usize> {
        let start = self.0.saturating_mul(slots).min(total);
        start..start.saturating_add(slots).min(total)
    }

    /// Refuse a page the view does not have, naming how many it has.
    pub fn checked(self, total: usize, slots: usize) -> Result<Page, PageError> {
        let pages = Page::count(total, slots);
        if self.0 < pages {
            Ok(self)
        } else {
            Err(PageError::OutOfRange {
                page: self.0,
                pages,
            })
        }
    }

    /// The readout: `1 of 2`.
    pub fn label(self, total: usize, slots: usize) -> String {
        format!("{} of {}", self.0, Page::count(total, slots))
    }
}

/// Why a `page` command line is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageError {
    /// The page is past the view's last one; the view has `pages` pages.
    OutOfRange {
        /// The page that was asked for.
        page: usize,
        /// How many pages the view has.
        pages: usize,
    },
}

// --- the promise table -----------------------------------------------------

/// Where a view sits: a block grid's position, or a wireless grid's open menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// The grid block at a position.
    Grid([i32; 3]),
    /// The crafting grid block at a position (its menu's view).
    CraftingGrid([i32; 3]),
    /// The pattern grid block at a position (its menu's view).
    PatternGrid([i32; 3]),
    /// A wireless grid's open menu: its player and window id.
    Wireless { player: u128, window: i32 },
}

/// A view's identity in the promise table: the dimension it is in, the network
/// it shows and which view it is.
///
/// The network is part of the key because two *different* networks in one
/// dimension keep separate stock: keying by dimension alone made each hide the
/// other's items (an over-exclusion, never a duplication).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ViewKey {
    /// The dimension's id, e.g. `minecraft:the_end`.
    pub dimension: String,
    /// The network's root ([`Network::anchor`]); `None` for a network with no
    /// controller, whose view is empty and therefore promises nothing.
    pub network: Option<[i32; 3]>,
    /// Which view it is.
    pub place: Place,
}

impl ViewKey {
    /// The key of the view `place`, showing `network` in `dimension`.
    pub fn new(dimension: &str, network: Option<[i32; 3]>, place: Place) -> Self {
        ViewKey {
            dimension: dimension.to_owned(),
            network,
            place,
        }
    }
}

/// What every open view currently shows. Every grid exposes the *same* network
/// through real menu slots, so two views of one network must never show the
/// same items; [`Promises::promised_elsewhere`] is what a view sets aside before
/// it shows its network's stock (`view_with`).
#[derive(Debug, Default)]
pub struct Promises {
    views: std::collections::HashMap<ViewKey, Vec<(String, u32)>>,
}

impl Promises {
    /// Remember what the view `key` shows.
    pub fn record(&mut self, key: ViewKey, promised: Vec<(String, u32)>) {
        self.views.insert(key, promised);
    }

    /// The stacks every *other* view of the same network promises, which this
    /// view must set aside. A view of another network in the same dimension is
    /// not one of them: it holds its own stock.
    pub fn promised_elsewhere(&self, key: &ViewKey) -> Vec<(String, u32)> {
        self.views
            .iter()
            .filter(|(other, _)| {
                other.dimension == key.dimension
                    && other.network == key.network
                    && other.place != key.place
            })
            .flat_map(|(_, stacks)| stacks.iter().cloned())
            .collect()
    }

    /// Forget the views `keep` rejects: a broken grid must not keep hiding the
    /// network's stock from the others.
    pub fn retain(&mut self, mut keep: impl FnMut(&ViewKey) -> bool) {
        self.views.retain(|key, _| keep(key));
    }

    /// Forget the view at `place` wherever it is (a closed menu).
    pub fn release(&mut self, place: Place) {
        self.views.retain(|key, _| key.place != place);
    }
}

/// What a player's click did to one grid slot, as the next tick sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Delta<T> {
    /// The player took this much out of the slot: take it off the network.
    Withdraw { slot: usize, stack: T },
    /// The player put this much into the slot: insert it into the network.
    Deposit { slot: usize, stack: T },
}

/// Compare a grid's slots with what the port last put there and answer the
/// network operations a player's clicks and drags became. Only slots the port
/// owns are compared: a slot it marked `owned` (a stack the network could not
/// take) belongs to the player until they empty it.
pub fn deltas<T: Stored>(
    before: &[Option<T>],
    after: &[Option<T>],
    owned: &[bool],
) -> Vec<Delta<T>> {
    let mut out = Vec::new();
    for index in 0..before.len().max(after.len()) {
        if owned.get(index).copied().unwrap_or(false) {
            continue;
        }
        let old = before.get(index).and_then(|slot| slot.as_ref());
        let new = after.get(index).and_then(|slot| slot.as_ref());
        match (old, new) {
            (None, None) => {}
            (Some(old), None) => out.push(Delta::Withdraw {
                slot: index,
                stack: old.clone(),
            }),
            (None, Some(new)) => out.push(Delta::Deposit {
                slot: index,
                stack: new.clone(),
            }),
            (Some(old), Some(new)) if old.key() == new.key() => match new.count().cmp(&old.count())
            {
                std::cmp::Ordering::Less => out.push(Delta::Withdraw {
                    slot: index,
                    stack: old.with_count(old.count() - new.count()),
                }),
                std::cmp::Ordering::Greater => out.push(Delta::Deposit {
                    slot: index,
                    stack: new.with_count(new.count() - old.count()),
                }),
                std::cmp::Ordering::Equal => {}
            },
            (Some(old), Some(new)) => {
                out.push(Delta::Withdraw {
                    slot: index,
                    stack: old.clone(),
                });
                out.push(Delta::Deposit {
                    slot: index,
                    stack: new.clone(),
                });
            }
        }
    }
    out
}

// --- the network-bound item (slice 4) --------------------------------------

/// The transmitter a wireless grid is bound to: its dimension and its block,
/// upstream's `GlobalPos` in the `refinedstorage:network_location` component.
///
/// The dimension is part of the binding, not just the position: the same
/// coordinates in another dimension are another transmitter, which is why the
/// use has to resolve the level by name before it can read the network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    dimension: String,
    pos: [i32; 3],
}

impl Binding {
    /// A binding to the transmitter block at `pos` in `dimension`.
    pub fn new(dimension: impl Into<String>, pos: [i32; 3]) -> Self {
        Binding {
            dimension: dimension.into(),
            pos,
        }
    }

    /// The bound dimension's id (`minecraft:the_end`).
    pub fn dimension(&self) -> &str {
        &self.dimension
    }

    /// The bound transmitter's block position.
    pub fn pos(&self) -> [i32; 3] {
        self.pos
    }

    /// Whether this binding names the block at `pos` in `dimension`.
    pub fn describes(&self, dimension: &str, pos: [i32; 3]) -> bool {
        self.dimension == dimension && self.pos == pos
    }
}

/// How much of a grid resource a click moves (upstream's `GridExtractMode` and
/// the two of `GridInsertMode` this port needs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtractMode {
    /// The whole resource, capped by its maximum stack size.
    Entire,
    /// Half of that, rounded down.
    Half,
    /// One item.
    Single,
}

/// How many of a stored resource `mode` moves when it is withdrawn from a
/// network with `total` of it; `max_stack` is the resource's maximum stack size.
///
/// Transcribed from upstream's `GridOperationsImpl`: the base amount is
/// `min(total, max_stack)`, `Half` is that halved unless it is one item, and
/// `Single` is one.
pub fn extract_amount(total: u32, max_stack: u32, mode: ExtractMode) -> u32 {
    let available = total.min(max_stack);
    match mode {
        ExtractMode::Entire => available,
        ExtractMode::Half if available <= 1 => available,
        ExtractMode::Half => available / 2,
        ExtractMode::Single => available.min(1),
    }
}

/// How many of a resource a deposit moves: a whole stack in `Entire` mode, one
/// item in `Single` mode (upstream's `GridOperationsImpl.insert`).
pub fn insert_amount(max_stack: u32, mode: ExtractMode) -> u32 {
    match mode {
        ExtractMode::Entire | ExtractMode::Half => max_stack,
        ExtractMode::Single => 1,
    }
}

/// Which part of a grid menu a click landed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    /// One of the menu's own slots, which show the network's resources.
    View,
    /// One of the player's own inventory slots below the view.
    Inventory,
}

/// What the cursor (the stack the player carries, upstream's `getCarried`)
/// holds, as far as a click cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cursor {
    /// Nothing.
    Empty,
    /// The resource the click concerns, with `room` items to spare.
    Same { room: u32 },
    /// Another resource, so it can only be put down.
    Other,
}

/// Where a withdrawal goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    /// Onto the cursor, as a normal click does.
    Cursor,
    /// Straight into the player's inventory, as a shift-click does.
    Inventory,
}

/// What a click on a player's own inventory slot does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorMove {
    /// Take the slot's stack (`half` for a right click: half of it, rounded up).
    Take { half: bool },
    /// Put the cursor's stack into an empty slot (`one` for a right click).
    Place { one: bool },
    /// Top the slot up from the cursor (`one` for a right click).
    Merge { one: bool },
    /// Exchange the cursor's resource with the slot's.
    Swap,
    /// Nothing moves.
    Nothing,
}

/// What a click in a grid menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// Take resources off the network.
    Withdraw {
        /// How much of the resource.
        mode: ExtractMode,
        /// Where it goes.
        to: Destination,
    },
    /// Put the cursor's resource onto the network.
    Deposit {
        /// How much of it.
        mode: ExtractMode,
    },
    /// The player's own inventory's cursor rules.
    Inventory(CursorMove),
    /// Nothing moves.
    Nothing,
}

/// What a click does in a grid menu whose own slots show the network's
/// resources: `region` where it landed, `slot_has` whether that slot holds
/// anything, `cursor` what the player carries, `button` the mouse button (0
/// left, 1 right) and `shift` whether it is a shift-click (the menu's quick-move
/// click mode).
///
/// Transcribed from upstream's `AbstractGridScreen`: a click on a resource slot
/// withdraws when the cursor can take the resource and deposits when it cannot
/// (or when it is a different resource, or the slot is empty); a shift-click
/// always withdraws to the player's inventory, or deposits the clicked stack
/// from it. A plain click on the player's own inventory is the cursor's.
pub fn plan_click(region: Region, slot_has: bool, cursor: Cursor, button: u8, shift: bool) -> Plan {
    let withdraw_mode = if button == 1 {
        ExtractMode::Half
    } else {
        ExtractMode::Entire
    };
    let deposit_mode = if button == 1 {
        ExtractMode::Single
    } else {
        ExtractMode::Entire
    };
    match region {
        Region::Inventory if shift => {
            if slot_has {
                Plan::Deposit {
                    mode: ExtractMode::Entire,
                }
            } else {
                Plan::Nothing
            }
        }
        Region::Inventory => Plan::Inventory(inventory_click(slot_has, cursor, button)),
        Region::View if shift => {
            if slot_has {
                Plan::Withdraw {
                    mode: ExtractMode::Entire,
                    to: Destination::Inventory,
                }
            } else {
                Plan::Nothing
            }
        }
        Region::View => {
            let takes = match cursor {
                Cursor::Empty => slot_has,
                Cursor::Same { room } => slot_has && room > 0,
                Cursor::Other => false,
            };
            if takes {
                Plan::Withdraw {
                    mode: withdraw_mode,
                    to: Destination::Cursor,
                }
            } else if cursor != Cursor::Empty {
                Plan::Deposit { mode: deposit_mode }
            } else {
                Plan::Nothing
            }
        }
    }
}

/// The cursor's own rules in the player's inventory, as vanilla's left and
/// right clicks: an empty cursor takes, a cursor puts down or merges, another
/// resource swaps.
pub fn inventory_click(slot_has: bool, cursor: Cursor, button: u8) -> CursorMove {
    let right = button == 1;
    match (cursor, slot_has) {
        (Cursor::Empty, true) => CursorMove::Take { half: right },
        (Cursor::Empty, false) => CursorMove::Nothing,
        (Cursor::Same { .. }, true) => CursorMove::Merge { one: right },
        (Cursor::Same { .. }, false) => CursorMove::Place { one: right },
        (Cursor::Other, true) => CursorMove::Swap,
        (Cursor::Other, false) => CursorMove::Place { one: right },
    }
}

// --- the network's energy (slice 8) ---------------------------------------

/// The controller's buffer, in FE (upstream
/// `DefaultEnergyUsage.CONTROLLER_CAPACITY`).
pub const CONTROLLER_CAPACITY: u32 = 1000;

/// What a controller charges: nothing (upstream `ControllerNetworkNode
/// ::getEnergyUsage` is 0; the controller is the network's provider).
pub const CONTROLLER_USAGE: u32 = 0;

/// What a cable charges: nothing (upstream `DefaultEnergyUsage.CABLE`).
pub const CABLE_USAGE: u32 = 0;

/// What a grid charges per tick it works (upstream `DefaultEnergyUsage.GRID`).
pub const GRID_USAGE: u32 = 10;

/// The crafting grid's charge per tick: upstream
/// `DefaultEnergyUsage.CRAFTING_GRID` (14), the same as the pattern grid's.
pub const CRAFTING_GRID_USAGE: u32 = 14;

/// What a disk drive charges per tick, plus [`DISK_DRIVE_PER_DISK_USAGE`] for
/// each disk in it (upstream `DISK_DRIVE` and `DISK_DRIVE_PER_DISK`).
pub const DISK_DRIVE_USAGE: u32 = 10;
pub const DISK_DRIVE_PER_DISK_USAGE: u32 = 4;

/// What each transfer machine charges per work pass (upstream `IMPORTER` and
/// `EXPORTER`).
pub const IMPORTER_USAGE: u32 = 2;
pub const EXPORTER_USAGE: u32 = 2;

/// What a wireless transmitter charges per tick (upstream
/// `WIRELESS_TRANSMITTER`).
pub const TRANSMITTER_USAGE: u32 = 16;

/// What an external storage charges per tick (upstream
/// `DefaultEnergyUsage.EXTERNAL_STORAGE`).
pub const EXTERNAL_STORAGE_USAGE: u32 = 6;

/// What an interface charges per tick (upstream `DefaultEnergyUsage.INTERFACE`;
/// the external storage's 6 is a different node).
pub const INTERFACE_USAGE: u32 = 4;

/// The output half's charge: upstream's `RelayOutputNetworkNode.getEnergyUsage`
/// answers the 8 FE only while at least one component is delegated, and 0 when
/// nothing is passed through. The port delegates storage when the relay is
/// configured to pass it, so that is the `passing` flag.
pub fn relay_output_usage(passing: bool) -> u32 {
    if passing { RELAY_OUTPUT_USAGE } else { 0 }
}

/// What each upgrade adds to the holder's charge (upstream `SPEED_UPGRADE`,
/// `STACK_UPGRADE`, `RANGE_UPGRADE` and `CREATIVE_RANGE_UPGRADE`).
pub const SPEED_UPGRADE_USAGE: u32 = 4;
pub const STACK_UPGRADE_USAGE: u32 = 16;
pub const RANGE_UPGRADE_USAGE: u32 = 8;
pub const CREATIVE_RANGE_UPGRADE_USAGE: u32 = 0;

/// A node's upgrades, as the charge cares about them: the four counts that
/// upstream's `UpgradeContainer.getEnergyUsage` asks each item for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fit {
    pub speed: u32,
    pub stack: u32,
    pub range: u32,
    pub creative_range: bool,
    /// Which storage-block tier a block is (0 = 1k … 3 = 64k, 4 = creative);
    /// the charge is `storage_block_usage(tier)`.
    pub storage_tier: usize,
}

/// What one node charges: one tick for the always-on nodes (a grid, a drive, a
/// transmitter, a cable), one work pass for a machine (upstream's throttled
/// ticker calls `doWork` every interval, and `doWork` is where the charge is
/// taken). `disks` is how many storage disks a drive holds.
pub fn usage(kind: Kind, fit: Fit, disks: u32) -> u32 {
    match kind {
        Kind::Controller => CONTROLLER_USAGE,
        Kind::Cable => CABLE_USAGE,
        Kind::Grid => GRID_USAGE,
        Kind::CraftingGrid => CRAFTING_GRID_USAGE,
        Kind::PatternGrid => PATTERN_GRID_USAGE,
        Kind::DiskDrive => DISK_DRIVE_USAGE + DISK_DRIVE_PER_DISK_USAGE * disks,
        Kind::WirelessTransmitter => {
            let range = if fit.creative_range {
                CREATIVE_RANGE_UPGRADE_USAGE
            } else {
                RANGE_UPGRADE_USAGE * fit.range.min(MAX_RANGE_UPGRADES)
            };
            TRANSMITTER_USAGE + range
        }
        Kind::Importer => {
            IMPORTER_USAGE
                + SPEED_UPGRADE_USAGE * fit.speed.min(MAX_SPEED_UPGRADES)
                + STACK_UPGRADE_USAGE * fit.stack.min(MAX_STACK_UPGRADES)
        }
        Kind::Exporter => {
            EXPORTER_USAGE
                + SPEED_UPGRADE_USAGE * fit.speed.min(MAX_SPEED_UPGRADES)
                + STACK_UPGRADE_USAGE * fit.stack.min(MAX_STACK_UPGRADES)
        }
        Kind::ExternalStorage => EXTERNAL_STORAGE_USAGE,
        Kind::Interface => INTERFACE_USAGE,
        // One relay block is two nodes; the tick charges each one separately
        // (8 input + 8 output while storage is passed). `usage` is the input
        // node's own charge, matching upstream's `RelayInputNetworkNode`.
        Kind::Relay => RELAY_INPUT_USAGE,
        // One storage block is one storage node, charged by its own tier
        // (DefaultEnergyUsage ONE_K..SIXTY_FOUR_K_STORAGE_BLOCK).
        Kind::StorageBlock => storage_block_usage(fit.storage_tier),
        // The detector is an always-on network node: 2 FE/tick upstream
        // (`DefaultEnergyUsage.DETECTOR`), independent of upgrades.
        Kind::Detector => DETECTOR_USAGE,
        // The monitor is an always-on network node: 4 FE/tick upstream
        // (`DefaultEnergyUsage.STORAGE_MONITOR`), independent of upgrades.
        Kind::StorageMonitor => STORAGE_MONITOR_USAGE,
        // A portable grid has no per-tick charge: it pays per use from its
        // own buffer (`charge_portable_item`/`charge_portable_block`).
        Kind::PortableGrid => 0,
    }
}

/// What a network holds and what a node about to work needs, in FE. Upstream's
/// gate is `stored >= getEnergyUsage()` (`calculateActive`), and an active
/// node's `doWork` takes exactly that charge (`AbstractNetworkNode.doWork`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Energy {
    pub stored: u32,
    pub usage: u32,
}

impl Energy {
    pub fn new(stored: u32, usage: u32) -> Self {
        Energy { stored, usage }
    }

    /// Whether the node may work: upstream's `stored >= usage`.
    pub fn energized(self) -> bool {
        self.stored >= self.usage
    }

    /// What the network holds after one charge, or `None` when it cannot pay
    /// it (the node then does no work, and nothing is taken).
    pub fn draw(self) -> Option<u32> {
        self.energized().then(|| self.stored - self.usage)
    }
}

/// The controller's `energy_type`: upstream's four levels
/// (`ControllerEnergyType`), chosen from the stored/capacity ratio by
/// `ControllerNetworkNode.getState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnergyType {
    Off,
    NearlyOff,
    NearlyOn,
    On,
}

impl EnergyType {
    /// The level a buffer is at: `pct >= 0.4` on, `>= 0.3` nearly on, `>= 0.01`
    /// nearly off, else off. The comparisons are integer so the thresholds are
    /// exact (400, 300 and 10 of 1000).
    pub fn of(stored: u32, capacity: u32) -> EnergyType {
        if capacity == 0 {
            return EnergyType::Off;
        }
        let capacity = u64::from(capacity);
        let stored = u64::from(stored).min(capacity);
        if stored * 100 >= capacity * 40 {
            EnergyType::On
        } else if stored * 100 >= capacity * 30 {
            EnergyType::NearlyOn
        } else if stored * 100 >= capacity {
            EnergyType::NearlyOff
        } else {
            EnergyType::Off
        }
    }

    /// The value the block's `energy_type` state carries.
    pub fn property(self) -> &'static str {
        match self {
            EnergyType::Off => "off",
            EnergyType::NearlyOff => "nearly_off",
            EnergyType::NearlyOn => "nearly_on",
            EnergyType::On => "on",
        }
    }
}

/// The `energy_type` value a controller's block must be written with, or
/// `None` when it already carries it: the level its buffer is at, compared with
/// the state read back from the block itself. A controller replaced at the same
/// position (a break and a re-place, or another colour) starts at its default
/// state, so a remembered last-written level would leave it showing `off` while
/// its network holds energy - the state, not a cache, is the truth.
pub fn energy_property(current: Option<&str>, stored: u32, capacity: u32) -> Option<&'static str> {
    let level = EnergyType::of(stored, capacity).property();
    (current != Some(level)).then_some(level)
}

/// A network's whole buffer: what each of its controllers holds. A controller
/// with no energy still counts as a controller (the network is structurally
/// online), so the sum, not the count, is what gates every node.
pub fn bank(stored: impl IntoIterator<Item = u32>) -> u32 {
    stored.into_iter().sum()
}

// --- the wireless grid's own buffer (slice 9) ------------------------------

/// What a wireless grid item holds, in FE (upstream
/// `DefaultEnergyUsage.WIRELESS_GRID_CAPACITY`): the item carries its own
/// buffer, charged before it is used, so a portable grid is not the network's
/// battery.
pub const WIRELESS_GRID_CAPACITY: u32 = 1000;

/// What one use of the wireless grid costs its own buffer (upstream
/// `DefaultEnergyUsage.WIRELESS_GRID_OPEN`, `WIRELESS_GRID_INSERT` and
/// `WIRELESS_GRID_EXTRACT`).
pub const WIRELESS_GRID_OPEN: u32 = 5;
pub const WIRELESS_GRID_INSERT: u32 = 5;
pub const WIRELESS_GRID_EXTRACT: u32 = 5;

/// The three things a wireless grid charges its own buffer for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WirelessUse {
    /// Opening the grid's view.
    Open,
    /// A deposit from the player into the network.
    Insert,
    /// A withdrawal from the network to the player.
    Extract,
}

impl WirelessUse {
    /// What this use costs: the reference's three constants.
    pub fn cost(self) -> u32 {
        match self {
            WirelessUse::Open => WIRELESS_GRID_OPEN,
            WirelessUse::Insert => WIRELESS_GRID_INSERT,
            WirelessUse::Extract => WIRELESS_GRID_EXTRACT,
        }
    }
}

/// The wireless grid's own buffer after `used` is paid for, or a refusal that
/// names the *item's* energy (upstream's `ItemEnergyStorage`), so a player can
/// tell an empty grid from an empty network.
pub fn charge_item(stored: u32, used: WirelessUse) -> Result<u32, Refusal> {
    let cost = used.cost();
    Energy::new(stored, cost)
        .draw()
        .ok_or(Refusal::NoItemEnergy { stored, cost })
}

// --- the portable grid (slice 26) -----------------------------------------

/// The portable grid's buffer capacity: upstream
/// `DefaultEnergyUsage.PORTABLE_GRID_CAPACITY`.
pub const PORTABLE_GRID_CAPACITY: u32 = 1000;

/// What opening the portable grid's view costs: upstream
/// `DefaultEnergyUsage.PORTABLE_GRID_OPEN`.
pub const PORTABLE_GRID_OPEN: u32 = 5;

/// What a deposit through the portable grid costs: upstream
/// `DefaultEnergyUsage.PORTABLE_GRID_INSERT`.
pub const PORTABLE_GRID_INSERT: u32 = 5;

/// What a withdrawal through the portable grid costs: upstream
/// `DefaultEnergyUsage.PORTABLE_GRID_EXTRACT`.
pub const PORTABLE_GRID_EXTRACT: u32 = 5;

/// The portable grid's view slots: the 9×6 menu minus the one disk slot.
pub const PORTABLE_VIEW_SLOTS: usize = GRID_SLOTS - 1;

/// What a portable grid's buffer pays for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortableUse {
    /// Opening the grid's view.
    Open,
    /// A deposit from the player into the disk.
    Insert,
    /// A withdrawal from the disk to the player.
    Extract,
}

impl PortableUse {
    /// What this use costs: the reference's three constants.
    pub fn cost(self) -> u32 {
        match self {
            PortableUse::Open => PORTABLE_GRID_OPEN,
            PortableUse::Insert => PORTABLE_GRID_INSERT,
            PortableUse::Extract => PORTABLE_GRID_EXTRACT,
        }
    }
}

/// The portable grid item's buffer after `used` is paid for, or a refusal that
/// names the *item's* energy.
pub fn charge_portable_item(stored: u32, used: PortableUse) -> Result<u32, Refusal> {
    let cost = used.cost();
    Energy::new(stored, cost)
        .draw()
        .ok_or(Refusal::NoItemEnergy { stored, cost })
}

/// The portable grid block's buffer after `used` is paid for, or a refusal that
/// names the *block's* energy.
pub fn charge_portable_block(stored: u32, used: PortableUse) -> Result<u32, Refusal> {
    let cost = used.cost();
    Energy::new(stored, cost).draw().ok_or(Refusal::NoEnergy {
        stored,
        usage: cost,
    })
}

/// Whether a portable grid works: upstream's `PortableGrid.isGridActive` - a
/// disk to store in, and energy to use it (`isEnergyRequired` is always true
/// here, the port's no-config gap).
pub fn portable_active(has_disk: bool, stored: u32) -> bool {
    has_disk && stored > 0
}

/// What a click holds, as the portable grid's one disk slot cares: whether it
/// is a storage disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// An empty hand or cursor.
    Empty,
    /// A storage disk.
    Disk,
    /// Anything else.
    Other,
}

/// What a click on the portable grid's disk slot does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskSlotPlan {
    /// Leave both the slot and the player alone.
    Nothing,
    /// Move the held disk into the empty slot.
    Put,
    /// Move the slot's disk to the player.
    Take,
    /// The slot is no place for what is held.
    Refuse,
}

/// The disk slot's rule: one storage disk, nothing else, and a quick-move
/// always takes it out.
pub fn disk_slot_plan(slot_has_disk: bool, held: Held, quick_move: bool) -> DiskSlotPlan {
    if slot_has_disk {
        return if quick_move || held == Held::Empty {
            DiskSlotPlan::Take
        } else {
            DiskSlotPlan::Refuse
        };
    }
    match held {
        Held::Disk => DiskSlotPlan::Put,
        Held::Empty | Held::Other => DiskSlotPlan::Nothing,
    }
}

/// Whether `item_id` is a storage disk (any size, the creative one included):
/// the only thing the portable grid's disk slot takes.
pub fn is_storage_disk(item_id: &str) -> bool {
    disk_capacity(item_id).is_some()
}

// --- a broken block's own slots on its item (slice 10) ---------------------

/// A machine's filter entries: upstream's `ResourceContainerImpl.createForFilter`
/// makes a nine-slot container (`AbstractSimpleFilterContainerMenu.addSlots`
/// puts them first).
pub const MACHINE_FILTERS: usize = 9;

/// A machine's upgrade slots: upstream's `UpgradeContainer` default size.
pub const MACHINE_UPGRADES: usize = 4;

/// The transmitter's upgrade slots: the same `UpgradeContainer`, which its
/// `WirelessTransmitterBlockEntity` builds with no destination.
pub const TRANSMITTER_SLOTS: usize = MACHINE_UPGRADES;

impl Kind {
    /// Whether this block carries its own slots on its item when it is broken:
    /// the two machines (nine filter entries and four upgrades) and the
    /// transmitter (four upgrades) do. The controller, cable and grid have no
    /// slots, and a drive's nine slots are the player's disks — upstream drops
    /// those as items and keeps them off the drive's item, so the engine's own
    /// container spill stays the drive's route.
    pub fn carries_contents(self) -> bool {
        matches!(
            self,
            Kind::Importer | Kind::Exporter | Kind::WirelessTransmitter
        )
    }

    /// The slots this block's own container has, or zero for a block without
    /// one. A restore is clamped to it, so a doctored item cannot write into a
    /// slot the block does not have.
    pub fn own_slots(self) -> usize {
        match self {
            Kind::Importer | Kind::Exporter => MACHINE_FILTERS + MACHINE_UPGRADES,
            Kind::WirelessTransmitter => TRANSMITTER_SLOTS,
            Kind::Controller
            | Kind::Cable
            | Kind::DiskDrive
            | Kind::Grid
            | Kind::ExternalStorage => 0,
            Kind::Interface => INTERFACE_SLOTS * 2,
            Kind::Relay => 0,
            // A storage block's storage is a fixed-capacity component, not a
            // container of slots; it travels on its item through its own path.
            Kind::StorageBlock => 0,
            // The detector's config is saved NBT on its block entity, not a
            // container of slots (slice 19).
            Kind::Detector => 0,
            // The monitor's configured resource is saved NBT too (slice 20);
            // its GUI filter slot is not part of this port's machine shape.
            Kind::StorageMonitor => 0,
            // The portable grid's disk lives in a saved component (the item)
            // or saved data (the block), not a container of slots.
            Kind::PortableGrid => 0,
            // The crafting grid's matrix is saved NBT on its block entity and
            // its view is the menu's; it registers no block container (slice 27).
            Kind::CraftingGrid => 0,
            // The pattern grid's matrix and pattern slots are the block's and
            // the menu's; nothing rides on its item (slice 28).
            Kind::PatternGrid => 0,
        }
    }
}

/// What a broken block carries on its item: every slot that held something,
/// with the slot index it held it in. `None` when the container was empty, so
/// a plain machine drops a plain machine item.
pub fn carry<T: Clone>(slots: &[Option<T>]) -> Option<Vec<(u32, T)>> {
    let held: Vec<(u32, T)> = slots
        .iter()
        .enumerate()
        .filter_map(|(slot, stack)| Some((u32::try_from(slot).ok()?, stack.clone()?)))
        .collect();
    (!held.is_empty()).then_some(held)
}

/// The slots a carried list may restore into a container of `capacity` slots:
/// an index at or past it is dropped (the item is a player's data, not the
/// container's definition), and a slot named twice keeps its first entry.
pub fn restore<T: Clone>(carried: &[(u32, T)], capacity: usize) -> Vec<(u32, T)> {
    let mut out: Vec<(u32, T)> = Vec::with_capacity(carried.len().min(capacity));
    for (slot, stack) in carried {
        if *slot as usize >= capacity {
            continue;
        }
        if out.iter().any(|(taken, _)| taken == slot) {
            continue;
        }
        out.push((*slot, stack.clone()));
    }
    out
}

/// What a placement does to the stack in the hand that placed the machine
/// (slice 13). A carried payload belongs to the **unit** it rides on, and a
/// placement spends exactly one unit's payload:
///
/// - in survival the engine takes the placed unit off the stack after the
///   placement hook, so the units it did not place keep their own payload and
///   the hand is not the port's to rewrite;
/// - in creative the engine keeps the stack, so a payload that has been spent
///   comes off — but only when the placed unit was the whole stack. A stack of
///   two is two machines' worth of contents, and stripping the whole stack
///   because one of them was placed destroys the other's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacedHand {
    /// The engine takes the placed unit: leave the rest, payload included.
    EngineConsumes,
    /// The engine keeps the stack and the placed unit was all of it: strip it.
    StripPlaced,
    /// The engine keeps the stack and the other units still carry their own.
    UnplacedKeep,
}

/// What a placement of `count` units does to the hand, `creative` or not.
pub fn placed_hand(creative: bool, count: u32) -> PlacedHand {
    match (creative, count) {
        (false, _) => PlacedHand::EngineConsumes,
        (true, 0 | 1) => PlacedHand::StripPlaced,
        (true, _) => PlacedHand::UnplacedKeep,
    }
}

/// The count a hand keeps after one item leaves it — a disk into a drive — or
/// `None` when that was the last one. The insertion and this decrement are one
/// transaction: a disk that went in without the hand losing one is a duplicate,
/// and a hand that lost one without the disk going in is a loss.
pub fn after_taking_one(count: u32) -> Option<u32> {
    count.checked_sub(1).filter(|left| *left > 0)
}

/// What a break does with a machine's own slots (slice 13). Only a break that
/// hands an item over can carry them; every other break — creative, a tool the
/// block refuses, a destroyed block whose loot is never built — must leave the
/// container alone, because the engine's own spill is then the only copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakPlan {
    /// Take the slots before the removal and put them on the dropped item.
    Carry,
    /// Leave them: the engine spills the container as vanilla does.
    Spill,
}

/// The break plan for a break that will (`true`) or will not drop loot.
pub fn break_plan(drops_loot: bool) -> BreakPlan {
    if drops_loot {
        BreakPlan::Carry
    } else {
        BreakPlan::Spill
    }
}

/// What `block_drops` does with the slots a `BreakPlan::Carry` took: they ride
/// the machine item when the break emitted one, and fall back to the ground as
/// the items they were when it did not. Neither answer loses them, and both
/// together cannot duplicate them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarryPlan {
    /// The machine item is in the drop list: the payload goes on it.
    OnTheItem,
    /// It is not: drop the slots themselves, as the engine's spill would.
    BackOnTheGround,
}

/// The carry plan for a drop list that does (`true`) or does not hold the item.
pub fn carry_plan(item_in_drops: bool) -> CarryPlan {
    if item_in_drops {
        CarryPlan::OnTheItem
    } else {
        CarryPlan::BackOnTheGround
    }
}

/// The operator level both energy writes need: charging a network's buffer or
/// a held item's buffer is an operator action (it stands in for the FE cable
/// and charger this pin's harness has none of).
pub const ENERGY_LEVEL: u8 = 2;

/// Whether a command source at `level` may write energy. Checked in the two
/// commands' bodies as well as declared on them, so the gate does not rest on
/// the dispatcher alone.
pub fn may_write_energy(level: u8) -> bool {
    level >= ENERGY_LEVEL
}

/// The operator level the mutating network commands need: the monitor's
/// insert and extract, the relay's pass-through toggle and the grid search
/// filter all reach a network or a block at any coordinates the caller
/// names, so — like the energy writes — they are operator actions (review
/// fix, PR #1666 item 1). Declared on each mutating usage via `Command::op`
/// and re-checked in the command bodies.
pub const MUTATING_COMMAND_LEVEL: u8 = ENERGY_LEVEL;

/// Whether a command source at `level` may run a mutating network command.
pub fn may_mutate_network(level: u8) -> bool {
    level >= MUTATING_COMMAND_LEVEL
}

// --- the crafting grid (slice 27) -----------------------------------------

/// The crafting grid's 3x3 matrix: the menu's first nine slots (upstream
/// `RecipeMatrixContainer` of three by three).
pub const CRAFTING_MATRIX: usize = 9;

/// The result slot, right after the matrix (upstream's
/// `CraftingGridResultSlot`).
pub const CRAFTING_RESULT: usize = CRAFTING_MATRIX;

/// The view's slots in the crafting grid's menu: the 9x6 panel minus the
/// matrix and the result (upstream's view is the whole 54).
pub const CRAFTING_VIEW_SLOTS: usize = GRID_SLOTS - CRAFTING_MATRIX - 1;

/// The menu slot a crafting grid view entry sits in.
pub fn crafting_view_slot(index: usize) -> usize {
    CRAFTING_RESULT + 1 + index
}

/// What a slot of the crafting grid's menu is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CraftSlot {
    /// A cell of the 3x3 matrix, by row-major index.
    Matrix(usize),
    /// The result slot: taking it crafts.
    Result,
    /// An entry of the network view.
    View(usize),
    /// Beyond the menu's own slots.
    Outside,
}

/// What a menu slot is: the matrix first, then the result, then the view.
pub fn craft_slot(slot: usize) -> CraftSlot {
    if slot < CRAFTING_MATRIX {
        CraftSlot::Matrix(slot)
    } else if slot == CRAFTING_RESULT {
        CraftSlot::Result
    } else if slot < GRID_SLOTS {
        CraftSlot::View(slot - CRAFTING_RESULT - 1)
    } else {
        CraftSlot::Outside
    }
}

/// Where one craft takes an ingredient from (upstream
/// `CraftingGridResultSlot.doTake`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CraftTake {
    /// The matrix cell itself loses one item.
    Matrix,
    /// The network loses one item; the matrix cell stays as a template.
    Network,
}

/// Where a craft takes one cell's ingredient from: the network when the cell
/// holds exactly one item and the network holds it, else the cell
/// (upstream: `count > 1 || !transaction.extract(...)`).
pub fn craft_take(count: u32, network_has: bool) -> CraftTake {
    if count > 1 || !network_has {
        CraftTake::Matrix
    } else {
        CraftTake::Network
    }
}

/// Where a taken result goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultTake {
    /// Onto the cursor, which is empty or holds the same resource with room.
    Cursor,
    /// Straight into the player's inventory (a quick move).
    Inventory,
    /// Neither: the cursor holds another resource, or no room.
    Refuse,
}

/// Where the result goes: a quick move to the inventory, else the cursor when
/// it is empty or holds the same resource with room, else nowhere (a take that
/// cannot be placed consumes nothing).
pub fn result_take(
    cursor: Option<(&str, u32)>,
    output: (&str, u32),
    max: u32,
    quick: bool,
) -> ResultTake {
    if quick {
        return ResultTake::Inventory;
    }
    match cursor {
        None => ResultTake::Cursor,
        Some((key, count)) if key == output.0 && count.saturating_add(output.1) <= max => {
            ResultTake::Cursor
        }
        Some(_) => ResultTake::Refuse,
    }
}

/// Where a craft's remainder item goes (upstream
/// `useIngredientWithRemainingItem`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemainderRoute {
    /// Into the cell it emptied.
    Slot,
    /// Merged into the cell that still holds the same resource.
    Merge,
    /// Handed to the player: the cell holds something else.
    Inventory,
}

/// Where a remainder goes, seen against what the cell holds after the craft.
pub fn remainder_route(slot_after: Option<&str>, remainder: &str) -> RemainderRoute {
    match slot_after {
        None => RemainderRoute::Slot,
        Some(key) if key == remainder => RemainderRoute::Merge,
        Some(_) => RemainderRoute::Inventory,
    }
}

// --- the pattern grid (slice 28) ------------------------------------------

/// The pattern grid's charge per tick: upstream
/// `DefaultEnergyUsage.PATTERN_GRID` (14, the crafting grid's own).
pub const PATTERN_GRID_USAGE: u32 = 14;

/// Which pattern a pattern grid works with (upstream `PatternType`): the
/// crafting matrix with its matched result, or nine processing inputs and
/// nine processing outputs. The stonecutter and smithing-table types are
/// further GUI button modes the pin cannot draw; they are not carried
/// (recorded deviation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternType {
    /// The 3x3 matrix and the result it matches.
    Crafting,
    /// Nine input cells and nine output cells: a resource list each.
    Processing,
}

impl PatternType {
    /// The type's saved name (upstream's `getSerializedName`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Crafting => "crafting",
            Self::Processing => "processing",
        }
    }

    /// Parse [`PatternType::as_str`]; none for an unknown name.
    pub fn from_name(text: &str) -> Option<Self> {
        match text {
            "crafting" => Some(Self::Crafting),
            "processing" => Some(Self::Processing),
            _ => None,
        }
    }
}

/// The pattern grid's 3x3 matrix: the menu's first nine slots (upstream
/// `PatternGridBlockEntity`'s crafting matrix).
pub const PATTERN_MATRIX: usize = 9;

/// The result preview slot, right after the matrix (upstream's disabled
/// crafting result).
pub const PATTERN_RESULT: usize = PATTERN_MATRIX;

/// The pattern input slot: a pattern item goes here (upstream's
/// `patternInput`).
pub const PATTERN_INPUT: usize = PATTERN_RESULT + 1;

/// The pattern output slot: the encoded pattern appears here (upstream's
/// `PatternOutputContainer`).
pub const PATTERN_OUTPUT: usize = PATTERN_INPUT + 1;

/// The view's slots in the pattern grid's menu: the 9x6 panel minus the
/// matrix, the result and the two pattern slots (upstream's view is the whole
/// 54).
pub const PATTERN_VIEW_SLOTS: usize = GRID_SLOTS - PATTERN_OUTPUT - 1;

/// The menu slot a pattern grid view entry sits in.
pub fn pattern_view_slot(index: usize) -> usize {
    PATTERN_OUTPUT + 1 + index
}

/// The processing layout's first input cell (upstream's processing input
/// matrix): nine cells in row-major order.
pub const PROCESSING_INPUT: usize = 0;

/// The processing layout's first output cell, after the nine inputs.
pub const PROCESSING_OUTPUT: usize = PROCESSING_INPUT + 9;

/// The pattern input slot in the processing layout.
pub const PROCESSING_PATTERN_INPUT: usize = PROCESSING_OUTPUT + 9;

/// The pattern output slot in the processing layout.
pub const PROCESSING_PATTERN_OUTPUT: usize = PROCESSING_PATTERN_INPUT + 1;

/// The view's slots in the processing layout.
pub const PROCESSING_VIEW_SLOTS: usize = GRID_SLOTS - PROCESSING_PATTERN_OUTPUT - 1;

/// The menu slot a processing grid's view entry sits in.
pub fn processing_view_slot(index: usize) -> usize {
    PROCESSING_PATTERN_OUTPUT + 1 + index
}

/// What a slot of the processing layout's menu is: the nine inputs, the nine
/// outputs, the pattern input and output, then the view.
pub fn processing_slot(slot: usize) -> PatternSlot {
    if slot < PROCESSING_OUTPUT {
        PatternSlot::ProcessingInput(slot - PROCESSING_INPUT)
    } else if slot < PROCESSING_PATTERN_INPUT {
        PatternSlot::ProcessingOutput(slot - PROCESSING_OUTPUT)
    } else if slot == PROCESSING_PATTERN_INPUT {
        PatternSlot::Input
    } else if slot == PROCESSING_PATTERN_OUTPUT {
        PatternSlot::Output
    } else if slot < GRID_SLOTS {
        PatternSlot::View(slot - PROCESSING_PATTERN_OUTPUT - 1)
    } else {
        PatternSlot::Outside
    }
}

/// What a slot of the pattern grid's menu is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternSlot {
    /// A cell of the crafting 3x3 matrix, by row-major index.
    Matrix(usize),
    /// The result preview: the recipe the matrix matches.
    Result,
    /// The pattern input slot.
    Input,
    /// The pattern output slot.
    Output,
    /// An entry of the network view.
    View(usize),
    /// A processing input cell, by row-major index.
    ProcessingInput(usize),
    /// A processing output cell, by row-major index.
    ProcessingOutput(usize),
    /// Beyond the menu's own slots.
    Outside,
}

/// What a menu slot is: the matrix first, then the result, the input, the
/// output, then the view.
pub fn pattern_slot(slot: usize) -> PatternSlot {
    if slot < PATTERN_MATRIX {
        PatternSlot::Matrix(slot)
    } else if slot == PATTERN_RESULT {
        PatternSlot::Result
    } else if slot == PATTERN_INPUT {
        PatternSlot::Input
    } else if slot == PATTERN_OUTPUT {
        PatternSlot::Output
    } else if slot < GRID_SLOTS {
        PatternSlot::View(slot - PATTERN_OUTPUT - 1)
    } else {
        PatternSlot::Outside
    }
}

/// One resource of an encoded pattern: an item id and a count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternCell {
    /// The item id.
    pub id: String,
    /// How many items.
    pub count: u32,
}

impl PatternCell {
    /// A resource: its item id and count.
    pub fn new(id: impl Into<String>, count: u32) -> Self {
        PatternCell {
            id: id.into(),
            count,
        }
    }
}

/// One filled cell of an encoded pattern's 3x3 input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternEntry {
    /// The cell index, row-major in the 3x3.
    pub cell: usize,
    /// What the cell holds.
    pub stack: PatternCell,
}

/// An encoded pattern, as the pattern item carries it: a crafting matrix with
/// its result, or a processing input list with its output list (upstream
/// `CraftingPatternState` / `ProcessingPatternState`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EncodedPattern {
    /// A crafting pattern: the filled matrix cells and the crafted result.
    Crafting {
        /// The filled matrix cells, in cell order.
        input: Vec<PatternEntry>,
        /// The result the matrix matches.
        output: PatternCell,
    },
    /// A processing pattern: the filled input cells and output cells.
    Processing {
        /// The filled input cells, in cell order.
        input: Vec<PatternEntry>,
        /// The filled output cells, in cell order.
        output: Vec<PatternEntry>,
    },
}

impl EncodedPattern {
    /// Encode a 3x3 matrix into a crafting pattern: only filled cells, in
    /// cell order, each with its id and count; none when the matrix is empty.
    pub fn encode(matrix: &[Option<PatternCell>], output: PatternCell) -> Option<Self> {
        let input = filled_cells(matrix, PATTERN_MATRIX);
        (!input.is_empty()).then_some(Self::Crafting { input, output })
    }

    /// Encode nine processing inputs and nine outputs: only filled cells, in
    /// cell order; none unless both sides hold something (upstream
    /// `createProcessingPattern` refuses an empty input or output).
    pub fn encode_processing(
        inputs: &[Option<PatternCell>],
        outputs: &[Option<PatternCell>],
    ) -> Option<Self> {
        let input = filled_cells(inputs, PATTERN_MATRIX);
        let output = filled_cells(outputs, PATTERN_MATRIX);
        (!input.is_empty() && !output.is_empty()).then_some(Self::Processing { input, output })
    }

    /// Which pattern type this is.
    pub fn pattern_type(&self) -> PatternType {
        match self {
            Self::Crafting { .. } => PatternType::Crafting,
            Self::Processing { .. } => PatternType::Processing,
        }
    }

    /// The filled input cells, in cell order.
    pub fn input(&self) -> &[PatternEntry] {
        match self {
            Self::Crafting { input, .. } | Self::Processing { input, .. } => input,
        }
    }

    /// The crafting result, none for a processing pattern.
    pub fn output(&self) -> Option<&PatternCell> {
        match self {
            Self::Crafting { output, .. } => Some(output),
            Self::Processing { .. } => None,
        }
    }

    /// The filled output cells, empty for a crafting pattern.
    pub fn outputs(&self) -> &[PatternEntry] {
        match self {
            Self::Crafting { .. } => &[],
            Self::Processing { output, .. } => output,
        }
    }

    /// The input cells this pattern encodes back into: nine cells, the
    /// filled ones at their indices.
    pub fn decode_input(&self) -> Vec<Option<PatternCell>> {
        cells_of(self.input(), PATTERN_MATRIX)
    }

    /// The output cells this pattern encodes back into: nine cells for a
    /// processing pattern, none for a crafting one (its result is matched
    /// from the matrix, not held in a cell).
    pub fn decode_output(&self) -> Vec<Option<PatternCell>> {
        match self {
            Self::Crafting { .. } => Vec::new(),
            Self::Processing { output, .. } => cells_of(output, PATTERN_MATRIX),
        }
    }

    /// One line naming the pattern's inputs and output(s), for the info
    /// command.
    pub fn summary(&self) -> String {
        let inputs = cells_text(self.input());
        match self {
            Self::Crafting { output, .. } => format!("{inputs} -> {} x{}", output.id, output.count),
            Self::Processing { output, .. } => format!("{inputs} -> {}", cells_text(output)),
        }
    }

    /// The stable text the pattern item's component carries:
    /// `crafting|cell=id:count;…|output:count` or
    /// `processing|cell=id:count;…|cell=id:count;…`.
    pub fn to_state(&self) -> String {
        match self {
            Self::Crafting { input, output } => {
                let cells = entries_text(input);
                format!("crafting|{cells}|{}:{}", output.id, output.count)
            }
            Self::Processing { input, output } => {
                let inputs = entries_text(input);
                let outputs = entries_text(output);
                format!("processing|{inputs}|{outputs}")
            }
        }
    }

    /// Parse [`EncodedPattern::to_state`]; none for a malformed text.
    pub fn from_state(state: &str) -> Option<Self> {
        let mut parts = state.split('|');
        match parts.next()? {
            "crafting" => {
                let input = parse_entries(parts.next()?)?;
                let output = parse_cell(parts.next()?)?;
                if parts.next().is_some() {
                    return None;
                }
                (!input.is_empty()).then_some(Self::Crafting { input, output })
            }
            "processing" => {
                let input = parse_entries(parts.next()?)?;
                let output = parse_entries(parts.next()?)?;
                if parts.next().is_some() {
                    return None;
                }
                let both = !input.is_empty() && !output.is_empty();
                both.then_some(Self::Processing { input, output })
            }
            _ => None,
        }
    }
}

/// The filled cells of `cells` in cell order, each with its id and count.
fn filled_cells(cells: &[Option<PatternCell>], limit: usize) -> Vec<PatternEntry> {
    cells
        .iter()
        .take(limit)
        .enumerate()
        .filter_map(|(cell, stack)| stack.clone().map(|stack| PatternEntry { cell, stack }))
        .collect()
}

/// `count` menu cells from entries, the filled ones at their indices.
fn cells_of(entries: &[PatternEntry], count: usize) -> Vec<Option<PatternCell>> {
    let mut cells: Vec<Option<PatternCell>> = (0..count).map(|_| None).collect();
    for entry in entries {
        if entry.cell < count {
            cells[entry.cell] = Some(entry.stack.clone());
        }
    }
    cells
}

/// `id xcount, …` for the info line.
fn cells_text(entries: &[PatternEntry]) -> String {
    entries
        .iter()
        .map(|entry| format!("{} x{}", entry.stack.id, entry.stack.count))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `cell=id:count;…` for the state text.
fn entries_text(entries: &[PatternEntry]) -> String {
    entries
        .iter()
        .map(|entry| format!("{}={}:{}", entry.cell, entry.stack.id, entry.stack.count))
        .collect::<Vec<_>>()
        .join(";")
}

/// Parse [`entries_text`]: cells under nine, no duplicate cell, counts at
/// least one.
fn parse_entries(text: &str) -> Option<Vec<PatternEntry>> {
    let mut entries: Vec<PatternEntry> = Vec::new();
    for entry in text.split(';').filter(|entry| !entry.is_empty()) {
        let (cell, stack) = entry.split_once('=')?;
        let cell: usize = cell.parse().ok()?;
        if cell >= PATTERN_MATRIX || entries.iter().any(|held| held.cell == cell) {
            return None;
        }
        entries.push(PatternEntry {
            cell,
            stack: parse_cell(stack)?,
        });
    }
    entries.sort_by_key(|entry| entry.cell);
    Some(entries)
}

/// One `id:count` resource of a pattern state, the count at least one.
fn parse_cell(text: &str) -> Option<PatternCell> {
    let (id, count) = text.rsplit_once(':')?;
    let count: u32 = count.parse().ok()?;
    if id.is_empty() || count == 0 {
        return None;
    }
    Some(PatternCell::new(id, count))
}

/// What the pattern input slot holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternHeld {
    /// Nothing, or something that is not a pattern.
    Empty,
    /// A pattern item with no encoded state.
    Blank,
    /// A pattern item carrying an encoded pattern.
    Encoded,
}

/// What a pattern grid does on its next refresh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternAction {
    /// Write the encoded pattern to the output and consume the blank input.
    Encode,
    /// Copy the encoded pattern's cells back into the matrix.
    Decode,
    /// Nothing to do.
    Idle,
}

/// The pattern grid's next step, from what the input slot holds, whether the
/// output is empty and whether the active type is ready to encode (crafting:
/// the matrix matches a recipe; processing: both resource lists are non-empty).
pub fn pattern_action(held: PatternHeld, output_empty: bool, ready: bool) -> PatternAction {
    match held {
        PatternHeld::Encoded => PatternAction::Decode,
        PatternHeld::Blank if output_empty && ready => PatternAction::Encode,
        PatternHeld::Blank | PatternHeld::Empty => PatternAction::Idle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test resource: `key` is the item id, counts free-form.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct TestItem {
        id: &'static str,
        count: u32,
    }

    impl TestItem {
        fn new(id: &'static str, count: u32) -> Self {
            TestItem { id, count }
        }
    }

    impl Stored for TestItem {
        fn key(&self) -> String {
            self.id.to_owned()
        }
        fn count(&self) -> u32 {
            self.count
        }
        fn with_count(&self, count: u32) -> Self {
            TestItem { id: self.id, count }
        }
    }

    /// One stack of a test item holds 64.
    fn stack_of(_entry: &TestItem) -> u32 {
        64
    }

    fn disk_with(id: &'static str, count: u32) -> Disk<TestItem> {
        let mut disk = Disk::new(CAPACITY_1K);
        assert_eq!(disk.insert(TestItem::new(id, count)), count);
        disk
    }

    /// A full controller's worth of energy against a transmitter's charge: the
    /// power side of every admission that is not about energy.
    fn powered() -> Energy {
        Energy::new(CONTROLLER_CAPACITY, TRANSMITTER_USAGE)
    }

    // --- network -----------------------------------------------------------

    #[test]
    fn kind_maps_the_four_blocks_and_nothing_else() {
        assert_eq!(
            Kind::from_block("refinedstorage:controller"),
            Some(Kind::Controller)
        );
        assert_eq!(Kind::from_block("refinedstorage:cable"), Some(Kind::Cable));
        assert_eq!(
            Kind::from_block("refinedstorage:disk_drive"),
            Some(Kind::DiskDrive)
        );
        assert_eq!(Kind::from_block("refinedstorage:grid"), Some(Kind::Grid));
        assert_eq!(
            Kind::from_block("refinedstorage:wireless_transmitter"),
            Some(Kind::WirelessTransmitter)
        );
        assert_eq!(
            Kind::from_block("refinedstorage:importer"),
            Some(Kind::Importer)
        );
        assert_eq!(
            Kind::from_block("refinedstorage:exporter"),
            Some(Kind::Exporter)
        );
        assert_eq!(Kind::from_block("minecraft:stone"), None);
        assert_eq!(Kind::from_block("refinedstorage:destructor"), None);
        assert_eq!(Kind::Controller.block_id(), "refinedstorage:controller");
        assert_eq!(
            Kind::WirelessTransmitter.block_id(),
            "refinedstorage:wireless_transmitter"
        );
        assert_eq!(Kind::Importer.machine_name(), Some("Importer"));
        assert_eq!(Kind::Exporter.machine_name(), Some("Exporter"));
        assert_eq!(Kind::Cable.machine_name(), None);
    }

    /// Upstream registers one grid block per colour (`Blocks.getGrid()` over
    /// the 16 grid blocks, `#refinedstorage:grids` naming every one), and they
    /// are all the same kind: a dyed grid that answered `None` here would never
    /// tick its view and its menu would never draw. `light_blue` is the base
    /// grid's own model, not a separate id; the dyed crafting and pattern grids
    /// are not carried yet.
    #[test]
    fn a_dyed_grid_is_a_grid() {
        for id in [
            "refinedstorage:white_grid",
            "refinedstorage:orange_grid",
            "refinedstorage:magenta_grid",
            "refinedstorage:yellow_grid",
            "refinedstorage:lime_grid",
            "refinedstorage:pink_grid",
            "refinedstorage:gray_grid",
            "refinedstorage:light_gray_grid",
            "refinedstorage:cyan_grid",
            "refinedstorage:purple_grid",
            "refinedstorage:blue_grid",
            "refinedstorage:brown_grid",
            "refinedstorage:green_grid",
            "refinedstorage:red_grid",
            "refinedstorage:black_grid",
        ] {
            assert_eq!(Kind::from_block(id), Some(Kind::Grid), "{id}");
        }
        assert_eq!(Kind::from_block("refinedstorage:grid"), Some(Kind::Grid));
    }

    /// Upstream registers one cable block per dye (16 in all,
    /// `#refinedstorage:cables` naming every one; the base `cable` is gray's
    /// own model, so there is no `gray_cable`), and they are all the same kind:
    /// a dyed cable that answered `None` here would never tick its six
    /// connection bits.
    #[test]
    fn a_dyed_cable_is_a_cable() {
        for id in [
            "refinedstorage:white_cable",
            "refinedstorage:orange_cable",
            "refinedstorage:magenta_cable",
            "refinedstorage:light_blue_cable",
            "refinedstorage:yellow_cable",
            "refinedstorage:lime_cable",
            "refinedstorage:pink_cable",
            "refinedstorage:light_gray_cable",
            "refinedstorage:cyan_cable",
            "refinedstorage:purple_cable",
            "refinedstorage:blue_cable",
            "refinedstorage:brown_cable",
            "refinedstorage:green_cable",
            "refinedstorage:red_cable",
            "refinedstorage:black_cable",
        ] {
            assert_eq!(Kind::from_block(id), Some(Kind::Cable), "{id}");
        }
        assert_eq!(Kind::from_block("refinedstorage:cable"), Some(Kind::Cable));
        assert_eq!(cable_color("refinedstorage:white_cable"), Some("white"));
        assert_eq!(cable_color("refinedstorage:black_cable"), Some("black"));
        assert_eq!(cable_color("refinedstorage:cable"), None);
        assert_eq!(cable_color("refinedstorage:grid"), None);
    }

    /// Upstream registers one controller block per dye (16 in all,
    /// `#refinedstorage:controllers` naming every one), and each is the base
    /// controller's kind: a dyed controller that answered `None` here would
    /// never tick, hold energy, or make its network online. `light_blue` is the
    /// base controller's own model, not a separate id.
    #[test]
    fn a_dyed_controller_is_a_controller() {
        for id in [
            "refinedstorage:white_controller",
            "refinedstorage:orange_controller",
            "refinedstorage:magenta_controller",
            "refinedstorage:yellow_controller",
            "refinedstorage:lime_controller",
            "refinedstorage:pink_controller",
            "refinedstorage:gray_controller",
            "refinedstorage:light_gray_controller",
            "refinedstorage:cyan_controller",
            "refinedstorage:purple_controller",
            "refinedstorage:blue_controller",
            "refinedstorage:brown_controller",
            "refinedstorage:green_controller",
            "refinedstorage:red_controller",
            "refinedstorage:black_controller",
        ] {
            assert_eq!(Kind::from_block(id), Some(Kind::Controller), "{id}");
        }
        assert_eq!(
            Kind::from_block("refinedstorage:controller"),
            Some(Kind::Controller)
        );
    }

    /// Upstream registers one detector block per dye (16 in all,
    /// `#refinedstorage:detectors` naming every one), and each is the base
    /// detector's kind: a dyed detector that answered `None` here would never
    /// tick, read its saved configuration or power its redstone state.
    /// `light_blue` is the base detector's own model, not a separate id.
    #[test]
    fn a_dyed_detector_is_a_detector() {
        for id in [
            "refinedstorage:white_detector",
            "refinedstorage:orange_detector",
            "refinedstorage:magenta_detector",
            "refinedstorage:yellow_detector",
            "refinedstorage:lime_detector",
            "refinedstorage:pink_detector",
            "refinedstorage:gray_detector",
            "refinedstorage:light_gray_detector",
            "refinedstorage:cyan_detector",
            "refinedstorage:purple_detector",
            "refinedstorage:blue_detector",
            "refinedstorage:brown_detector",
            "refinedstorage:green_detector",
            "refinedstorage:red_detector",
            "refinedstorage:black_detector",
        ] {
            assert_eq!(Kind::from_block(id), Some(Kind::Detector), "{id}");
        }
        assert_eq!(
            Kind::from_block("refinedstorage:detector"),
            Some(Kind::Detector)
        );
    }

    /// Upstream's `ColoredConnectionStrategy`: two dyed cables join only when
    /// their colours match, while the default gray cable joins every one. The
    /// network fill is the observable: from a white cable it reaches a
    /// controller and the default cable beside it but not a black one.
    #[test]
    fn a_dyed_cable_joins_its_own_colour_and_the_default_one() {
        let white = Node::plain(Kind::Cable).colored("white");
        let black = Node::plain(Kind::Cable).colored("black");
        let gray = Node::plain(Kind::Cable);
        assert!(links(white, Node::plain(Kind::Controller), [1, 0, 0]));
        assert!(links(white, gray, [1, 0, 0]));
        assert!(links(white, white, [1, 0, 0]));
        assert!(!links(white, black, [1, 0, 0]));
        let world = |pos: [i32; 3]| match pos {
            [0, 0, 0] => vec![Node::plain(Kind::Controller)],
            [1, 0, 0] => vec![white],
            [2, 0, 0] => vec![black],
            [1, 1, 0] => vec![gray],
            _ => vec![],
        };
        let net = network([1, 0, 0], world);
        assert_eq!(
            net.nodes.len(),
            3,
            "the controller and the default cable join the white one, the black does not"
        );
    }

    /// Upstream registers one crafting grid block per dye (16 in all,
    /// `#refinedstorage:crafting_grids` naming every one), and each is the same
    /// kind as the base: a dyed crafting grid that answered `None` here would
    /// never tick its matrix nor open its menu. `light_blue` is the base's own
    /// model, not a separate id.
    #[test]
    fn a_dyed_crafting_grid_is_a_crafting_grid() {
        for id in [
            "refinedstorage:white_crafting_grid",
            "refinedstorage:orange_crafting_grid",
            "refinedstorage:magenta_crafting_grid",
            "refinedstorage:yellow_crafting_grid",
            "refinedstorage:lime_crafting_grid",
            "refinedstorage:pink_crafting_grid",
            "refinedstorage:gray_crafting_grid",
            "refinedstorage:light_gray_crafting_grid",
            "refinedstorage:cyan_crafting_grid",
            "refinedstorage:purple_crafting_grid",
            "refinedstorage:blue_crafting_grid",
            "refinedstorage:brown_crafting_grid",
            "refinedstorage:green_crafting_grid",
            "refinedstorage:red_crafting_grid",
            "refinedstorage:black_crafting_grid",
        ] {
            assert_eq!(Kind::from_block(id), Some(Kind::CraftingGrid), "{id}");
        }
        assert_eq!(
            Kind::from_block("refinedstorage:crafting_grid"),
            Some(Kind::CraftingGrid)
        );
    }

    /// The same for the pattern grids: one block per dye, all the pattern
    /// grid's kind, so their encode rule and their menu run.
    #[test]
    fn a_dyed_pattern_grid_is_a_pattern_grid() {
        for id in [
            "refinedstorage:white_pattern_grid",
            "refinedstorage:orange_pattern_grid",
            "refinedstorage:magenta_pattern_grid",
            "refinedstorage:yellow_pattern_grid",
            "refinedstorage:lime_pattern_grid",
            "refinedstorage:pink_pattern_grid",
            "refinedstorage:gray_pattern_grid",
            "refinedstorage:light_gray_pattern_grid",
            "refinedstorage:cyan_pattern_grid",
            "refinedstorage:purple_pattern_grid",
            "refinedstorage:blue_pattern_grid",
            "refinedstorage:brown_pattern_grid",
            "refinedstorage:green_pattern_grid",
            "refinedstorage:red_pattern_grid",
            "refinedstorage:black_pattern_grid",
        ] {
            assert_eq!(Kind::from_block(id), Some(Kind::PatternGrid), "{id}");
        }
        assert_eq!(
            Kind::from_block("refinedstorage:pattern_grid"),
            Some(Kind::PatternGrid)
        );
    }

    #[test]
    fn a_controller_cable_drive_and_grid_are_one_online_network() {
        let nodes = [
            (Kind::Controller, [0, 64, 0]),
            (Kind::Cable, [1, 64, 0]),
            (Kind::DiskDrive, [2, 64, 0]),
            (Kind::Grid, [3, 64, 0]),
        ];
        let net = network(nodes[1].1, |pos| {
            nodes
                .iter()
                .find(|(_, at)| *at == pos)
                .map(|(kind, _)| Node::plain(*kind))
        });
        assert_eq!(net.nodes.len(), 4);
        assert!(net.online());
        assert_eq!(net.count(Kind::Cable), 1);
        assert_eq!(
            net.of_kind(Kind::DiskDrive).collect::<Vec<_>>(),
            vec![[2, 64, 0]]
        );
    }

    #[test]
    fn a_network_without_a_controller_is_offline() {
        let nodes = [
            (Kind::Cable, [0, 64, 0]),
            (Kind::DiskDrive, [1, 64, 0]),
            (Kind::Grid, [2, 64, 0]),
        ];
        let net = network([0, 64, 0], |pos| {
            nodes
                .iter()
                .find(|(_, at)| *at == pos)
                .map(|(kind, _)| Node::plain(*kind))
        });
        assert_eq!(net.nodes.len(), 3);
        assert!(!net.online(), "no controller means no network");
    }

    #[test]
    fn a_gap_or_a_diagonal_disconnects_a_network() {
        let nodes = [
            (Kind::Controller, [0, 64, 0]),
            (Kind::Grid, [2, 64, 0]),
            (Kind::DiskDrive, [1, 65, 0]),
        ];
        let at = |pos| {
            nodes
                .iter()
                .find(|(_, at)| *at == pos)
                .map(|(kind, _)| Node::plain(*kind))
        };
        let net = network([0, 64, 0], at);
        assert_eq!(net.nodes, vec![(Kind::Controller, [0, 64, 0])]);
        assert!(net.online());
        assert_eq!(
            net.count(Kind::Grid),
            0,
            "one block gap is not a connection"
        );
        let other = network([2, 64, 0], at);
        assert!(!other.online(), "a lone grid is its own offline network");
    }

    #[test]
    fn six_faces_are_the_neighbours() {
        assert_eq!(
            neighbours([0, 0, 0]),
            [
                [0, 0, -1],
                [1, 0, 0],
                [0, 0, 1],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0]
            ]
        );
    }

    #[test]
    fn the_flood_fill_stops_at_the_cap() {
        // A wall of `NETWORK_CAP + 8` cables: the fill reports the cut.
        let at = |pos: [i32; 3]| {
            (pos[1] == 0 && pos[2] == 0 && (0..NETWORK_CAP as i32 + 8).contains(&pos[0]))
                .then_some(Node::plain(Kind::Cable))
        };
        let net = network([0, 0, 0], at);
        assert_eq!(net.nodes.len(), NETWORK_CAP);
        assert!(net.truncated);
    }

    // --- the wireless transmitter ------------------------------------------

    /// A tiny world: the nodes it holds, by position.
    fn world(nodes: &[(Node, [i32; 3])]) -> impl FnMut([i32; 3]) -> Option<Node> + '_ {
        move |pos| {
            nodes
                .iter()
                .find(|(_, at)| *at == pos)
                .map(|(node, _)| *node)
        }
    }

    #[test]
    fn every_face_has_an_offset_an_opposite_and_a_property_name() {
        assert_eq!(Face::North.offset(), [0, 0, -1]);
        assert_eq!(Face::Up.offset(), [0, 1, 0]);
        assert_eq!(Face::Down.opposite(), Face::Up);
        assert_eq!(Face::East.opposite(), Face::West);
        for face in [
            Face::North,
            Face::East,
            Face::South,
            Face::West,
            Face::Up,
            Face::Down,
        ] {
            assert_eq!(face.opposite().opposite(), face);
            assert_eq!(
                Face::from_property(face.property()),
                Some(face),
                "a written property reads back as the same face"
            );
            assert!(neighbours([0, 0, 0]).contains(&face.offset()));
        }
        assert_eq!(Face::from_property("middle"), None);
    }

    #[test]
    fn a_transmitter_joins_the_network_through_its_facing_side_only() {
        // controller 0 - cable 1 - transmitter 2, the cable west of it.
        let nodes = [
            (Node::plain(Kind::Controller), [0, 64, 0]),
            (Node::plain(Kind::Cable), [1, 64, 0]),
        ];
        // Facing the cable: one online network of three.
        let mut facing_cable = nodes.to_vec();
        facing_cable.push((
            Node::facing(Kind::WirelessTransmitter, Face::West),
            [2, 64, 0],
        ));
        let net = network([2, 64, 0], world(&facing_cable));
        assert_eq!(net.nodes.len(), 3);
        assert!(
            net.online(),
            "facing the cable joins the controller's network"
        );

        // Facing up: nothing on its face, so it is its own offline component and
        // the cable's component does not reach it either.
        let mut facing_away = nodes.to_vec();
        facing_away.push((
            Node::facing(Kind::WirelessTransmitter, Face::Up),
            [2, 64, 0],
        ));
        let tx = network([2, 64, 0], world(&facing_away));
        assert_eq!(
            tx.nodes,
            vec![(Kind::WirelessTransmitter, [2, 64, 0])],
            "a transmitter that faces nothing is alone"
        );
        assert!(!tx.online());
        let cable = network([1, 64, 0], world(&facing_away));
        assert_eq!(
            cable.nodes.len(),
            2,
            "the cable does not reach it from behind"
        );
        assert!(cable.online());
    }

    #[test]
    fn a_transmitter_takes_the_side_it_faces_when_the_neighbour_is_the_one_asking() {
        // Two transmitters facing each other: each is the other's facing
        // neighbour, so they are one component of their own — and the cable
        // behind the first (which it faces away from) does not reach either.
        let nodes = [
            (Node::plain(Kind::Controller), [0, 64, 0]),
            (Node::plain(Kind::Cable), [1, 64, 0]),
            (
                Node::facing(Kind::WirelessTransmitter, Face::East),
                [2, 64, 0],
            ),
            (
                Node::facing(Kind::WirelessTransmitter, Face::West),
                [3, 64, 0],
            ),
        ];
        let pair = network([2, 64, 0], world(&nodes));
        assert_eq!(pair.nodes.len(), 2);
        assert_eq!(pair.count(Kind::WirelessTransmitter), 2);
        assert!(!pair.online(), "no controller among them");
        let cable = network([1, 64, 0], world(&nodes));
        assert_eq!(
            cable.nodes.len(),
            2,
            "the cable's network is the controller and itself"
        );
        assert!(cable.online());
    }

    // --- the detector's direction (slice 37) --------------------------------

    #[test]
    fn a_detector_joins_every_side_but_the_back_of_the_face_it_points_at() {
        // controller 0 - cable 1 - detector 2 - cable 3
        let world = |direction: Option<Face>| {
            move |pos: [i32; 3]| match pos {
                [0, 64, 0] => vec![Node::plain(Kind::Controller)],
                [1, 64, 0] => vec![Node::plain(Kind::Cable)],
                [2, 64, 0] => vec![detector_node(direction)],
                [3, 64, 0] => vec![Node::plain(Kind::Cable)],
                _ => Vec::new(),
            }
        };
        // Pointing east: the west side is the back, so the west cable's
        // component is the controller and itself, and the east cable reaches
        // the detector but the detector does not leave west from there.
        let west = network([0, 64, 0], world(Some(Face::East)));
        assert_eq!(west.nodes.len(), 2, "the back refuses the west cable");
        assert_eq!(west.count(Kind::Detector), 0, "the detector is not in it");
        let east = network([3, 64, 0], world(Some(Face::East)));
        assert_eq!(east.nodes.len(), 2, "the front joins the east cable");
        assert_eq!(east.count(Kind::Detector), 1);
        // Pointing west turns it around: the west cable now joins it.
        assert_eq!(
            network([0, 64, 0], world(Some(Face::West))).nodes.len(),
            3,
            "the detector joins the west cable when it points west"
        );
        assert_eq!(
            network([3, 64, 0], world(Some(Face::West))).nodes.len(),
            1,
            "and the east cable is alone"
        );
        // No readable direction (upstream's null): every side joins.
        assert_eq!(network([0, 64, 0], world(None)).nodes.len(), 4);
        assert_eq!(network([3, 64, 0], world(None)).nodes.len(), 4);
    }

    // --- the relay (slice 16) ------------------------------------------------

    /// A tiny world with two relay nodes at one position, as `node_at` answers
    /// for the relay block: an input node joining every face but `output`, and
    /// an output node joining only `output`.
    fn relay_world(output: Face) -> impl FnMut([i32; 3]) -> Vec<Node> {
        move |pos| match pos {
            [0, 64, 0] => vec![Node::plain(Kind::Controller)],
            [1, 64, 0] => vec![Node::plain(Kind::Cable)],
            [2, 64, 0] => vec![
                Node::all_but(Kind::Relay, output),
                Node::facing(Kind::Relay, output),
            ],
            [3, 64, 0] => vec![Node::plain(Kind::Cable)],
            [4, 64, 0] => vec![Node::plain(Kind::Controller)],
            _ => Vec::new(),
        }
    }

    #[test]
    fn a_relay_keeps_the_two_networks_separate_through_its_two_faces() {
        // Upstream's RelayInputConnectionStrategy joins every side except the
        // output face; the output node joins only that face. With pass-through
        // off, the controller at 0 and the controller at 4 are two networks.
        let at = relay_world(Face::East);
        let left = network([0, 64, 0], at);
        assert_eq!(
            left.nodes,
            vec![
                (Kind::Controller, [0, 64, 0]),
                (Kind::Cable, [1, 64, 0]),
                (Kind::Relay, [2, 64, 0]),
            ],
            "the input side reaches the relay's input node, never its output"
        );
        assert!(left.online());
        let right = network([3, 64, 0], relay_world(Face::East));
        assert_eq!(
            right.nodes,
            vec![
                (Kind::Cable, [3, 64, 0]),
                (Kind::Controller, [4, 64, 0]),
                (Kind::Relay, [2, 64, 0]),
            ],
            "the output side reaches the relay's output node, never its input"
        );
        assert!(right.online());
    }

    #[test]
    fn a_relay_in_pass_through_mode_joins_the_two_networks() {
        // Pass-through on: the input node also connects the output face, so
        // both faces are one network signal (upstream's default).
        let at = |pos: [i32; 3]| match pos {
            [2, 64, 0] => vec![
                Node::plain(Kind::Relay),
                Node::facing(Kind::Relay, Face::East),
            ],
            _ => relay_world(Face::East)(pos),
        };
        let net = network([0, 64, 0], at);
        assert_eq!(
            net.nodes.len(),
            6,
            "pass-through merges both faces: both relay nodes are reachable"
        );
        assert_eq!(net.count(Kind::Controller), 2);
        assert_eq!(net.count(Kind::Relay), 2);
    }

    #[test]
    fn only_the_output_side_of_a_relay_contains_its_output_face_neighbour() {
        // The role is not carried in the census (`(Kind, pos)` for both nodes),
        // so a reader recovers it from the network's block set: the output
        // node's side contains the block on its output face, the input's does not.
        let left = network([0, 64, 0], relay_world(Face::East));
        let right = network([3, 64, 0], relay_world(Face::East));
        let output_side = [3, 64, 0];
        assert!(
            !left.contains(output_side),
            "the input side has no output neighbour"
        );
        assert!(right.contains(output_side), "the output side has it");
        assert!(left.contains([2, 64, 0]) && right.contains([2, 64, 0]));
    }

    #[test]
    fn a_relay_charges_eight_fe_per_node_and_the_output_only_when_passing() {
        assert_eq!(RELAY_INPUT_USAGE, 8);
        assert_eq!(RELAY_OUTPUT_USAGE, 8);
        assert_eq!(
            usage(Kind::Relay, Fit::default(), 0),
            RELAY_INPUT_USAGE,
            "one relay block is two nodes, charged once each by its tick"
        );
        assert_eq!(
            relay_output_usage(true),
            RELAY_OUTPUT_USAGE,
            "a delegated component makes the output node pay"
        );
        assert_eq!(
            relay_output_usage(false),
            0,
            "no delegation: upstream's output node answers 0 FE"
        );
    }

    #[test]
    fn a_use_in_another_dimension_is_refused_as_such_even_when_offline() {
        assert_eq!(
            admit(false, false, powered(), 0.0, WIRELESS_RANGE),
            Err(Refusal::DifferentDimension),
            "upstream checks the dimension before the node's activeness"
        );
        assert_eq!(
            admit(true, false, powered(), 1.0, WIRELESS_RANGE),
            Err(Refusal::DifferentDimension)
        );
    }

    #[test]
    fn an_offline_transmitter_refuses_a_use_within_its_range() {
        assert_eq!(
            admit(false, true, powered(), 1.0, WIRELESS_RANGE),
            Err(Refusal::Offline)
        );
    }

    #[test]
    fn a_use_beyond_the_range_is_refused_naming_the_distance() {
        assert_eq!(
            admit(true, true, powered(), 16.5, WIRELESS_RANGE),
            Err(Refusal::OutOfRange {
                distance: 16.5,
                range: WIRELESS_RANGE
            })
        );
        assert_eq!(
            Refusal::OutOfRange {
                distance: 16.5,
                range: WIRELESS_RANGE
            }
            .to_string(),
            "out of range: 16.5 > 16 blocks"
        );
    }

    #[test]
    fn the_range_boundary_itself_is_accepted() {
        assert_eq!(admit(true, true, powered(), 16.0, WIRELESS_RANGE), Ok(()));
        assert!(admit(true, true, powered(), 16.000_1, WIRELESS_RANGE).is_err());
        assert_eq!(admit(true, true, powered(), 0.0, WIRELESS_RANGE), Ok(()));
    }

    #[test]
    fn the_distance_is_measured_from_the_transmitter_block_to_the_user() {
        // 1.5 blocks east, 1.5 blocks south of the block's corner: sqrt(2.25 + 2.25).
        let d = distance([42.5, 64.0, 2.5], [41, 64, 1]);
        assert!((d - 2.121_320_3).abs() < 1e-6, "distance was {d}");
        assert_eq!(distance([41.0, 64.0, 1.0], [41, 64, 1]), 0.0);
    }

    // --- the upgrade items and the range they raise (slice 6) --------------

    #[test]
    fn a_transmitter_without_upgrades_keeps_the_base_range() {
        assert_eq!(upgraded_range(0, false), WIRELESS_RANGE);
    }

    #[test]
    fn each_range_upgrade_adds_eight_blocks() {
        // upstream `RangeUpgradeWirelessTransmitterRangeModifier.modifyRange`:
        // `range + amountOfRangeUpgrades * rangeUpgradeRange`, with 8 per upgrade.
        assert_eq!(upgraded_range(1, false), 24);
        assert_eq!(upgraded_range(2, false), 32);
        assert_eq!(upgraded_range(4, false), 48);
    }

    #[test]
    fn a_fifth_range_upgrade_is_not_counted() {
        // upstream registers the range upgrade for a transmitter with maxAmount 4
        // and its `UpgradeContainer.canPlaceItem` refuses the fifth.
        assert_eq!(upgraded_range(5, false), 48);
        assert_eq!(upgraded_range(40, false), 48);
    }

    #[test]
    fn a_creative_range_upgrade_reaches_any_finite_distance() {
        let range = upgraded_range(0, true);
        assert_eq!(range, CREATIVE_RANGE);
        assert_eq!(admit(true, true, powered(), 1_000_000.0, range), Ok(()));
        assert_eq!(
            upgraded_range(4, true),
            CREATIVE_RANGE,
            "the creative upgrade has the highest priority and wins over the range ones"
        );
    }

    #[test]
    fn a_creative_range_upgrade_still_refuses_another_dimension() {
        // `WirelessTransmitterNetworkNodeContainer.isValid` checks the dimension
        // before the range, so the creative upgrade cannot cross one.
        assert_eq!(
            admit(true, false, powered(), 1.0, upgraded_range(0, true)),
            Err(Refusal::DifferentDimension)
        );
    }

    #[test]
    fn a_raised_range_accepts_what_the_base_range_refused() {
        // the differential the in-game leg uses: the same 17.0-block use.
        assert_eq!(
            admit(true, true, powered(), 17.0, upgraded_range(0, false)),
            Err(Refusal::OutOfRange {
                distance: 17.0,
                range: 16
            })
        );
        assert_eq!(
            admit(true, true, powered(), 17.0, upgraded_range(1, false)),
            Ok(())
        );
        assert_eq!(
            admit(true, true, powered(), 48.0, upgraded_range(4, false)),
            Ok(())
        );
        assert!(admit(true, true, powered(), 48.1, upgraded_range(4, false)).is_err());
    }

    #[test]
    fn a_range_is_named_in_blocks_unless_it_is_the_creative_one() {
        assert_eq!(range_label(upgraded_range(1, false)), "24 blocks");
        assert_eq!(range_label(WIRELESS_RANGE), "16 blocks");
        assert_eq!(range_label(upgraded_range(0, true)), "unlimited");
    }

    // --- the wireless grid's binding and its menu (slice 4) ----------------

    #[test]
    fn a_binding_names_a_dimension_and_a_position() {
        let binding = Binding::new("minecraft:the_end", [54, 64, 4]);
        assert_eq!(binding.dimension(), "minecraft:the_end");
        assert_eq!(binding.pos(), [54, 64, 4]);
        assert!(
            binding.describes("minecraft:the_end", [54, 64, 4]),
            "the binding describes the transmitter it was made on"
        );
        assert!(
            !binding.describes("minecraft:overworld", [54, 64, 4]),
            "the same coordinates in another dimension are another transmitter"
        );
        assert!(
            !binding.describes("minecraft:the_end", [54, 64, 5]),
            "the position is part of the binding"
        );
    }

    #[test]
    fn an_entire_extraction_is_capped_by_the_stack_size() {
        assert_eq!(extract_amount(5, 64, ExtractMode::Entire), 5);
        assert_eq!(extract_amount(200, 64, ExtractMode::Entire), 64);
        assert_eq!(extract_amount(0, 64, ExtractMode::Entire), 0);
    }

    #[test]
    fn a_half_extraction_is_floor_halved_and_one_item_stays_one() {
        // Upstream: `extractableAmount == 1 ? 1 : extractableAmount / 2`.
        assert_eq!(extract_amount(5, 64, ExtractMode::Half), 2);
        assert_eq!(extract_amount(4, 64, ExtractMode::Half), 2);
        assert_eq!(extract_amount(1, 64, ExtractMode::Half), 1);
        assert_eq!(extract_amount(200, 64, ExtractMode::Half), 32);
        assert_eq!(extract_amount(0, 64, ExtractMode::Half), 0);
    }

    #[test]
    fn a_single_extraction_takes_one() {
        assert_eq!(extract_amount(5, 64, ExtractMode::Single), 1);
        assert_eq!(extract_amount(0, 64, ExtractMode::Single), 0);
    }

    #[test]
    fn a_deposit_moves_a_whole_stack_or_one_item() {
        assert_eq!(insert_amount(64, ExtractMode::Entire), 64);
        assert_eq!(insert_amount(64, ExtractMode::Single), 1);
        assert_eq!(insert_amount(16, ExtractMode::Entire), 16);
    }

    #[test]
    fn a_left_click_on_a_view_slot_withdraws_the_whole_stack_to_the_cursor() {
        assert_eq!(
            plan_click(Region::View, true, Cursor::Empty, 0, false),
            Plan::Withdraw {
                mode: ExtractMode::Entire,
                to: Destination::Cursor
            }
        );
    }

    #[test]
    fn a_right_click_on_a_view_slot_withdraws_half() {
        assert_eq!(
            plan_click(Region::View, true, Cursor::Empty, 1, false),
            Plan::Withdraw {
                mode: ExtractMode::Half,
                to: Destination::Cursor
            }
        );
    }

    #[test]
    fn a_shift_click_on_a_view_slot_withdraws_to_the_inventory() {
        assert_eq!(
            plan_click(Region::View, true, Cursor::Empty, 0, true),
            Plan::Withdraw {
                mode: ExtractMode::Entire,
                to: Destination::Inventory
            }
        );
        // The cursor is ignored: a quick move always goes to the inventory.
        assert_eq!(
            plan_click(Region::View, true, Cursor::Same { room: 10 }, 1, true),
            Plan::Withdraw {
                mode: ExtractMode::Entire,
                to: Destination::Inventory
            }
        );
    }

    #[test]
    fn a_cursor_that_can_take_the_resource_withdraws_into_it() {
        assert_eq!(
            plan_click(Region::View, true, Cursor::Same { room: 10 }, 0, false),
            Plan::Withdraw {
                mode: ExtractMode::Entire,
                to: Destination::Cursor
            }
        );
    }

    #[test]
    fn a_cursor_with_another_resource_deposits_instead() {
        assert_eq!(
            plan_click(Region::View, true, Cursor::Other, 0, false),
            Plan::Deposit {
                mode: ExtractMode::Entire
            }
        );
        assert_eq!(
            plan_click(Region::View, true, Cursor::Other, 1, false),
            Plan::Deposit {
                mode: ExtractMode::Single
            }
        );
    }

    #[test]
    fn a_cursor_that_is_full_of_the_resource_deposits_instead() {
        assert_eq!(
            plan_click(Region::View, true, Cursor::Same { room: 0 }, 0, false),
            Plan::Deposit {
                mode: ExtractMode::Entire
            }
        );
    }

    #[test]
    fn an_empty_cursor_over_an_empty_slot_moves_nothing() {
        assert_eq!(
            plan_click(Region::View, false, Cursor::Empty, 0, false),
            Plan::Nothing
        );
        assert_eq!(
            plan_click(Region::View, false, Cursor::Empty, 1, false),
            Plan::Nothing
        );
    }

    #[test]
    fn an_empty_view_slot_takes_a_cursor_as_a_deposit() {
        assert_eq!(
            plan_click(Region::View, false, Cursor::Other, 0, false),
            Plan::Deposit {
                mode: ExtractMode::Entire
            }
        );
    }

    #[test]
    fn a_shift_click_in_the_inventory_deposits_that_stack() {
        assert_eq!(
            plan_click(Region::Inventory, true, Cursor::Empty, 0, true),
            Plan::Deposit {
                mode: ExtractMode::Entire
            }
        );
        assert_eq!(
            plan_click(Region::Inventory, false, Cursor::Empty, 0, true),
            Plan::Nothing
        );
    }

    #[test]
    fn an_plain_inventory_click_is_the_cursor_rules() {
        assert_eq!(
            plan_click(Region::Inventory, true, Cursor::Empty, 0, false),
            Plan::Inventory(CursorMove::Take { half: false })
        );
        assert_eq!(
            plan_click(Region::Inventory, true, Cursor::Empty, 1, false),
            Plan::Inventory(CursorMove::Take { half: true })
        );
        assert_eq!(
            plan_click(Region::Inventory, false, Cursor::Same { room: 5 }, 0, false),
            Plan::Inventory(CursorMove::Place { one: false })
        );
        assert_eq!(
            plan_click(Region::Inventory, false, Cursor::Other, 1, false),
            Plan::Inventory(CursorMove::Place { one: true })
        );
        assert_eq!(
            plan_click(Region::Inventory, true, Cursor::Same { room: 5 }, 0, false),
            Plan::Inventory(CursorMove::Merge { one: false })
        );
        assert_eq!(
            plan_click(Region::Inventory, true, Cursor::Same { room: 5 }, 1, false),
            Plan::Inventory(CursorMove::Merge { one: true })
        );
        assert_eq!(
            plan_click(Region::Inventory, true, Cursor::Other, 0, false),
            Plan::Inventory(CursorMove::Swap)
        );
        assert_eq!(
            plan_click(Region::Inventory, false, Cursor::Empty, 0, false),
            Plan::Inventory(CursorMove::Nothing)
        );
    }

    // --- one disk ----------------------------------------------------------

    #[test]
    fn every_storage_disk_id_names_its_capacity() {
        assert_eq!(
            disk_capacity("refinedstorage:1k_storage_disk"),
            Some(DiskCapacity::Items(1024))
        );
        assert_eq!(
            disk_capacity("refinedstorage:4k_storage_disk"),
            Some(DiskCapacity::Items(4096))
        );
        assert_eq!(
            disk_capacity("refinedstorage:16k_storage_disk"),
            Some(DiskCapacity::Items(16384))
        );
        assert_eq!(
            disk_capacity("refinedstorage:64k_storage_disk"),
            Some(DiskCapacity::Items(65536))
        );
        assert_eq!(
            disk_capacity("refinedstorage:creative_storage_disk"),
            Some(DiskCapacity::Unlimited)
        );
        assert_eq!(
            disk_capacity("refinedstorage:storage_housing"),
            None,
            "an ingredient is not a storage disk"
        );
        assert_eq!(disk_capacity("minecraft:paper"), None);
    }

    #[test]
    fn a_4k_disk_takes_four_times_what_a_1k_does() {
        let mut disk = Disk::<TestItem>::new(CAPACITY_4K);
        assert_eq!(disk.free(), 4096);
        assert_eq!(
            disk.insert(TestItem::new("minecraft:cobblestone", 4096)),
            4096
        );
        assert_eq!(disk.total(), 4096);
        assert_eq!(disk.free(), 0);
        assert_eq!(
            disk.insert(TestItem::new("minecraft:dirt", 1)),
            0,
            "a full 4k disk refuses the 4,097th item"
        );
        assert_eq!(disk.amount("minecraft:cobblestone"), 4096);
    }

    #[test]
    fn the_creative_disk_has_no_ceiling() {
        let mut disk = Disk::<TestItem>::unlimited();
        assert_eq!(disk.capacity(), DiskCapacity::Unlimited);
        assert_eq!(disk.free(), u64::MAX, "unlimited means no room count");
        assert_eq!(
            disk.insert(TestItem::new("minecraft:cobblestone", 65536)),
            65536
        );
        assert_eq!(
            disk.insert(TestItem::new("minecraft:cobblestone", 65536)),
            65536,
            "the creative disk keeps ingesting past the 64k ceiling"
        );
        assert_eq!(disk.total(), 131072);
    }

    #[test]
    fn a_saved_fuller_than_capacity_disk_is_cut_to_its_own_room() {
        let mut disk = Disk::<TestItem>::new(CAPACITY_4K);
        disk.set_entries(vec![TestItem::new("minecraft:cobblestone", 5000)]);
        assert_eq!(
            disk.total(),
            4096,
            "a 4k disk is cut to 4,096, not to the 1k default"
        );
    }

    #[test]
    fn the_saved_spelling_marks_the_creative_disk_zero() {
        assert_eq!(DiskCapacity::from_saved(4096), DiskCapacity::Items(4096));
        assert_eq!(
            DiskCapacity::from_saved(0),
            DiskCapacity::Unlimited,
            "0 is the only spelling upstream's null has in a component"
        );
        assert_eq!(DiskCapacity::Items(65536).saved(), 65536);
        assert_eq!(DiskCapacity::Unlimited.saved(), 0);
    }

    #[test]
    fn a_component_cannot_give_a_disk_more_room_than_its_item() {
        assert_eq!(
            DiskCapacity::Items(4096).clamp(DiskCapacity::Items(65536)),
            DiskCapacity::Items(4096),
            "the item's own capacity is the limit"
        );
        assert_eq!(
            DiskCapacity::Items(65536).clamp(DiskCapacity::Items(4096)),
            DiskCapacity::Items(4096)
        );
        assert_eq!(
            DiskCapacity::Unlimited.clamp(DiskCapacity::Items(4096)),
            DiskCapacity::Items(4096),
            "a 1k item's component cannot claim to be creative"
        );
        assert_eq!(
            DiskCapacity::Unlimited.clamp(DiskCapacity::Unlimited),
            DiskCapacity::Unlimited
        );
        assert_eq!(
            DiskCapacity::Items(4096).clamp(DiskCapacity::Unlimited),
            DiskCapacity::Items(4096)
        );
    }

    #[test]
    fn a_capacity_reads_back_as_its_room() {
        assert_eq!(DiskCapacity::Items(4096).label(), "4096 items");
        assert_eq!(DiskCapacity::Items(65536).label(), "65536 items");
        assert_eq!(DiskCapacity::Unlimited.label(), "unlimited");
    }

    // --- the in-place upgrade (slice 12) -----------------------------------

    #[test]
    fn every_storage_disk_names_its_own_part() {
        assert_eq!(
            storage_part_of_disk("refinedstorage:1k_storage_disk"),
            Some("refinedstorage:1k_storage_part")
        );
        assert_eq!(
            storage_part_of_disk("refinedstorage:4k_storage_disk"),
            Some("refinedstorage:4k_storage_part")
        );
        assert_eq!(
            storage_part_of_disk("refinedstorage:16k_storage_disk"),
            Some("refinedstorage:16k_storage_part")
        );
        assert_eq!(
            storage_part_of_disk("refinedstorage:64k_storage_disk"),
            Some("refinedstorage:64k_storage_part")
        );
        assert_eq!(
            storage_part_of_disk("refinedstorage:creative_storage_disk"),
            None,
            "upstream's creative variant has no storage part"
        );
        assert_eq!(storage_part_of_disk("refinedstorage:storage_housing"), None);
        assert_eq!(
            disk_of_variant("16k"),
            Some("refinedstorage:16k_storage_disk")
        );
        assert_eq!(
            disk_of_variant("creative"),
            Some("refinedstorage:creative_storage_disk")
        );
        assert_eq!(disk_of_variant("2k"), None);
        assert_eq!(
            disk_variant("refinedstorage:64k_storage_disk").map(|variant| variant.name),
            Some("64k")
        );
    }

    #[test]
    fn an_upgrade_takes_only_the_smaller_disks() {
        assert_eq!(
            upgrade_sources("refinedstorage:4k_storage_disk"),
            vec!["refinedstorage:1k_storage_disk"]
        );
        assert_eq!(
            upgrade_sources("refinedstorage:16k_storage_disk"),
            vec![
                "refinedstorage:1k_storage_disk",
                "refinedstorage:4k_storage_disk"
            ]
        );
        assert_eq!(
            upgrade_sources("refinedstorage:64k_storage_disk"),
            vec![
                "refinedstorage:1k_storage_disk",
                "refinedstorage:4k_storage_disk",
                "refinedstorage:16k_storage_disk"
            ]
        );
        assert!(
            upgrade_sources("refinedstorage:creative_storage_disk").is_empty(),
            "upstream returns an empty source set for a destination with no capacity"
        );
        assert!(upgrade_sources("minecraft:stick").is_empty());
    }

    #[test]
    fn an_upgrade_grid_is_exactly_one_disk_and_its_part() {
        let to = "refinedstorage:16k_storage_disk";
        let mut cells: [Option<&str>; 9] = [None; 9];
        cells[3] = Some("refinedstorage:4k_storage_disk");
        cells[4] = Some("refinedstorage:16k_storage_part");
        assert_eq!(
            upgrade_cells(&cells, to),
            Some(UpgradeGrid { disk: 3, part: 4 })
        );
        // A shapeless pair: any two cells, either order.
        let mut reversed: [Option<&str>; 9] = [None; 9];
        reversed[0] = Some("refinedstorage:16k_storage_part");
        reversed[8] = Some("refinedstorage:4k_storage_disk");
        assert_eq!(
            upgrade_cells(&reversed, to),
            Some(UpgradeGrid { disk: 8, part: 0 })
        );
        // A third item is not part of a two-ingredient recipe.
        cells[5] = Some("minecraft:diamond");
        assert_eq!(
            upgrade_cells(&cells, to),
            None,
            "a shapeless recipe of two ingredients accepts no third item"
        );
        cells[5] = None;
        // The destination's own size is not smaller, so it is no source.
        cells[3] = Some("refinedstorage:16k_storage_disk");
        assert_eq!(upgrade_cells(&cells, to), None);
        // Another tier's part is not this recipe's part.
        cells[3] = Some("refinedstorage:4k_storage_disk");
        cells[4] = Some("refinedstorage:64k_storage_part");
        assert_eq!(upgrade_cells(&cells, to), None);
        // Two source disks are not one.
        cells[4] = Some("refinedstorage:16k_storage_part");
        cells[6] = Some("refinedstorage:1k_storage_disk");
        assert_eq!(upgrade_cells(&cells, to), None);
        let empty: [Option<&str>; 9] = [None; 9];
        assert_eq!(upgrade_cells(&empty, to), None);
        assert_eq!(
            upgrade_cells(&cells, "refinedstorage:creative_storage_disk"),
            None,
            "the creative disk is never a destination: it has no capacity to grow into"
        );
    }

    #[test]
    fn an_upgraded_disk_keeps_its_contents_with_the_new_room() {
        let mut source = Disk::<TestItem>::new(CAPACITY_4K);
        assert_eq!(
            source.insert(TestItem::new("minecraft:cobblestone", 4096)),
            4096
        );
        let upgraded = upgraded_disk(&source, "refinedstorage:16k_storage_disk")
            .expect("a 4k disk upgrades into a 16k one");
        assert_eq!(upgraded.capacity(), DiskCapacity::Items(CAPACITY_16K));
        assert_eq!(upgraded.total(), 4096, "the contents came across");
        assert_eq!(
            upgraded.free(),
            12288,
            "the destination item's room, not the source's"
        );
        assert_eq!(upgraded.amount("minecraft:cobblestone"), 4096);
        let empty = upgraded_disk(
            &Disk::<TestItem>::new(CAPACITY_1K),
            "refinedstorage:64k_storage_disk",
        )
        .expect("an empty 1k disk upgrades into a 64k one");
        assert_eq!(empty.capacity(), DiskCapacity::Items(CAPACITY_64K));
        assert_eq!(empty.total(), 0);
        assert!(empty.entries().is_empty());
    }

    #[test]
    fn an_upgrade_refuses_a_disk_that_is_not_bigger() {
        let source = Disk::<TestItem>::new(CAPACITY_4K);
        assert_eq!(
            upgraded_disk(&source, "refinedstorage:4k_storage_disk"),
            None,
            "a disk does not upgrade into its own size"
        );
        assert_eq!(
            upgraded_disk(&source, "refinedstorage:1k_storage_disk"),
            None,
            "nor into a smaller one"
        );
        assert_eq!(
            upgraded_disk(&source, "refinedstorage:creative_storage_disk"),
            None,
            "the creative disk is not a destination: no capacity to grow into"
        );
        assert_eq!(upgraded_disk(&source, "minecraft:stick"), None);
        assert_eq!(
            upgraded_disk(
                &Disk::<TestItem>::unlimited(),
                "refinedstorage:64k_storage_disk"
            ),
            None,
            "the creative disk is never a source either"
        );
    }

    #[test]
    fn a_disk_takes_items_up_to_its_capacity() {
        let mut disk = Disk::<TestItem>::new(CAPACITY_1K);
        assert_eq!(disk.free(), 1024);
        assert_eq!(disk.insert(TestItem::new("minecraft:stone", 1000)), 1000);
        assert_eq!(disk.total(), 1000);
        let taken = disk.insert(TestItem::new("minecraft:dirt", 64));
        assert_eq!(taken, 24, "1024 - 1000 leaves 24 free");
        assert_eq!(disk.total(), 1024);
        assert_eq!(disk.free(), 0);
        assert_eq!(disk.amount("minecraft:stone"), 1000);
        assert_eq!(disk.amount("minecraft:dirt"), 24);
    }

    #[test]
    fn one_resource_accumulates_and_empty_entries_disappear() {
        let mut disk = disk_with("minecraft:diamond", 10);
        assert_eq!(disk.insert(TestItem::new("minecraft:diamond", 5)), 5);
        assert_eq!(disk.entries().len(), 1);
        assert_eq!(disk.amount("minecraft:diamond"), 15);
        let taken = disk.extract("minecraft:diamond", 15).expect("held");
        assert_eq!(taken.count(), 15);
        assert!(disk.entries().is_empty(), "an emptied resource is gone");
        assert!(disk.extract("minecraft:diamond", 1).is_none());
    }

    #[test]
    fn extraction_is_partial_when_the_disk_is_short() {
        let mut disk = disk_with("minecraft:diamond", 7);
        let taken = disk.extract("minecraft:diamond", 64).expect("held");
        assert_eq!(taken.count(), 7);
        assert!(disk.entries().is_empty());
    }

    #[test]
    fn a_change_is_stamped_with_the_disks_clock() {
        let mut disk = Disk::<TestItem>::new(CAPACITY_1K);
        disk.set_clock(7);
        disk.insert(TestItem::new("minecraft:gold_ingot", 3));
        assert_eq!(disk.time("minecraft:gold_ingot"), 7);
        disk.set_clock(9);
        disk.insert(TestItem::new("minecraft:diamond", 5));
        assert_eq!(disk.time("minecraft:diamond"), 9);
        assert_eq!(
            disk.time("minecraft:gold_ingot"),
            7,
            "an older change keeps its tick"
        );
        disk.extract("minecraft:gold_ingot", 1).expect("held");
        assert_eq!(
            disk.time("minecraft:gold_ingot"),
            9,
            "a later change moves it"
        );
    }

    #[test]
    fn a_saved_time_list_is_read_back_beside_the_entries() {
        let mut disk = disk_with("minecraft:gold_ingot", 3);
        disk.set_times(vec![("minecraft:gold_ingot".to_owned(), 12)]);
        assert_eq!(disk.time("minecraft:gold_ingot"), 12);
        assert_eq!(
            disk.time("minecraft:diamond"),
            0,
            "a resource with no saved time reads zero"
        );
        disk.set_entries(Vec::new());
        assert!(
            disk.times().is_empty(),
            "a gone resource's time is dropped: {:?}",
            disk.times()
        );
    }

    #[test]
    fn a_disk_keeps_a_bounded_number_of_resources() {
        let mut disk = Disk::<TestItem>::new(CAPACITY_1K);
        for index in 0..MAX_RESOURCES {
            let id: &'static str = Box::leak(format!("test:item{index}").into_boxed_str());
            assert_eq!(disk.insert(TestItem::new(id, 1)), 1);
        }
        assert_eq!(disk.entries().len(), MAX_RESOURCES);
        assert_eq!(
            disk.insert(TestItem::new("test:one_too_many", 1)),
            0,
            "a full disk refuses a new resource"
        );
    }

    #[test]
    fn a_saved_disk_never_exceeds_its_capacity() {
        let mut disk = Disk::<TestItem>::new(16);
        disk.set_entries(vec![
            TestItem::new("minecraft:stone", 10),
            TestItem::new("minecraft:dirt", 10),
            TestItem::new("minecraft:air", 0),
        ]);
        assert_eq!(
            disk.total(),
            16,
            "a hostile item component is cut to capacity"
        );
        assert_eq!(disk.entries().len(), 2);
    }

    // --- a storage source's configuration ----------------------------------

    #[test]
    fn an_access_mode_gates_one_direction_and_not_the_other() {
        let mut disks = [Disk::<TestItem>::new(CAPACITY_1K).with_access(AccessMode::Extract)];
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:stone", 4)),
            Some(TestItem::new("minecraft:stone", 4)),
            "an extract-only storage refuses every insertion"
        );
        assert_eq!(disks[0].total(), 0, "and stores nothing");
        disks[0].set_entries(vec![TestItem::new("minecraft:stone", 7)]);
        let taken = extract(&mut disks, "minecraft:stone", 3).expect("extraction still works");
        assert_eq!(taken.count(), 3);

        let mut disks = [Disk::<TestItem>::new(CAPACITY_1K).with_access(AccessMode::Insert)];
        assert_eq!(insert(&mut disks, TestItem::new("minecraft:dirt", 2)), None);
        assert_eq!(disks[0].total(), 2);
        assert!(
            extract(&mut disks, "minecraft:dirt", 1).is_none(),
            "an insert-only storage refuses every extraction"
        );
        assert_eq!(disks[0].total(), 2, "the refused extraction moved nothing");

        // The default does both, the differential for both refusals above.
        let mut disks = [Disk::<TestItem>::new(CAPACITY_1K)];
        assert_eq!(insert(&mut disks, TestItem::new("minecraft:gold", 5)), None);
        assert_eq!(
            extract(&mut disks, "minecraft:gold", 5).map(|stack| stack.count()),
            Some(5)
        );
        assert_eq!(AccessMode::default(), AccessMode::InsertExtract);
        assert_eq!(AccessMode::Extract.saved(), 2);
        assert_eq!(AccessMode::Extract.as_str(), "extract");
        assert_eq!(AccessMode::from_saved(1), AccessMode::Insert);
        assert_eq!(
            AccessMode::from_name("insert-extract"),
            Some(AccessMode::InsertExtract)
        );
        assert_eq!(AccessMode::from_name("sideways"), None);
        assert!(!AccessMode::Extract.allows_insert());
        assert!(AccessMode::Extract.allows_extract());
        assert!(AccessMode::Insert.allows_insert());
        assert!(!AccessMode::Insert.allows_extract());
    }

    #[test]
    fn a_higher_priority_storage_is_filled_and_emptied_first() {
        let mut disks = [
            Disk::<TestItem>::new(CAPACITY_1K),
            Disk::<TestItem>::new(CAPACITY_1K).with_priority(5, 0),
        ];
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:diamond", 1)),
            None
        );
        assert_eq!(
            disks[0].total(),
            0,
            "the default-priority storage took nothing"
        );
        assert_eq!(
            disks[1].total(),
            1,
            "the high insert priority storage took it"
        );

        // Extract priority is its own number: both hold one, the first goes.
        disks[0] = disks[0].clone().with_priority(0, 9);
        disks[0].set_entries(vec![TestItem::new("minecraft:diamond", 1)]);
        let taken = extract(&mut disks, "minecraft:diamond", 1).expect("held");
        assert_eq!(taken.count(), 1);
        assert_eq!(
            disks[0].total(),
            0,
            "the high extract priority storage emptied first"
        );
        assert_eq!(disks[1].total(), 1);
        assert_eq!(disks[1].insert_priority(), 5);
        assert_eq!(disks[0].extract_priority(), 9);
    }

    #[test]
    fn void_excess_destroys_what_an_allow_filter_cannot_store() {
        let allow = StorageFilter::new(
            vec!["minecraft:diamond".to_owned()],
            StorageFilterMode::Allow,
        );
        let mut disks = [Disk::<TestItem>::new(2)
            .with_filter(allow.clone())
            .with_void_excess(true)];
        disks[0].set_entries(vec![TestItem::new("minecraft:diamond", 2)]);
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:diamond", 1)),
            None,
            "the excess is voided, not reported back"
        );
        assert_eq!(disks[0].total(), 2, "it kept all it could");

        // Differential: without void excess the stack comes back.
        let mut disks = [Disk::<TestItem>::new(2).with_filter(allow.clone())];
        disks[0].set_entries(vec![TestItem::new("minecraft:diamond", 2)]);
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:diamond", 1)),
            Some(TestItem::new("minecraft:diamond", 1))
        );

        // And it only voids under an ALLOW filter (upstream's rule): a BLOCK
        // filter's storage refuses the excess like any full storage.
        let block = StorageFilter::new(vec!["minecraft:gold".to_owned()], StorageFilterMode::Block);
        let mut disks = [Disk::<TestItem>::new(2)
            .with_filter(block)
            .with_void_excess(true)];
        disks[0].set_entries(vec![TestItem::new("minecraft:diamond", 2)]);
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:diamond", 1)),
            Some(TestItem::new("minecraft:diamond", 1)),
            "a block filter never voids"
        );
        assert!(disks[0].void_excess());
    }

    #[test]
    fn fuzzy_mode_widens_a_filter_to_the_item_id() {
        let plain = "minecraft:diamond_sword#0#";
        let damaged = "minecraft:diamond_sword#5#";
        let exact = StorageFilter::new(
            vec!["minecraft:diamond_sword".to_owned()],
            StorageFilterMode::Allow,
        );
        assert!(exact.allows(plain), "a bare id names the default resource");
        assert!(!exact.allows(damaged), "exact mode compares the whole key");
        assert!(!exact.is_fuzzy());
        let fuzzy = exact.clone().with_fuzzy(true);
        assert!(fuzzy.is_fuzzy());
        assert!(fuzzy.allows(damaged), "fuzzy mode compares the item id");
        assert!(fuzzy.allows(plain));
        // A full key entry still matches itself in either mode.
        let full = StorageFilter::new(vec![damaged.to_owned()], StorageFilterMode::Allow);
        assert!(full.allows(damaged));
        assert!(full.clone().with_fuzzy(true).allows(damaged));
    }

    #[test]
    fn a_storage_config_carries_every_setting_onto_its_disk() {
        let config = StorageConfig {
            access: AccessMode::Extract,
            void_excess: true,
            insert_priority: 4,
            extract_priority: -2,
            fuzzy: true,
        };
        let disk = config.apply(Disk::<TestItem>::new(CAPACITY_1K));
        assert_eq!(disk.access(), AccessMode::Extract);
        assert!(disk.void_excess());
        assert_eq!(disk.insert_priority(), 4);
        assert_eq!(disk.extract_priority(), -2);
        assert!(disk.filter.is_fuzzy());
        // The applied mode is live, not just stored: this extract-only disk
        // refuses a deposit exactly as the hand-built one above does.
        let mut disks = [disk];
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:emerald", 1)),
            Some(TestItem::new("minecraft:emerald", 1))
        );
        assert_eq!(disks[0].total(), 0);
        assert_eq!(
            StorageConfig::default(),
            StorageConfig {
                access: AccessMode::InsertExtract,
                void_excess: false,
                insert_priority: 0,
                extract_priority: 0,
                fuzzy: false,
            }
        );
    }

    #[test]
    fn a_drive_config_and_filter_apply_to_its_disk_together() {
        let drive = DriveConfig {
            config: StorageConfig {
                access: AccessMode::InsertExtract,
                void_excess: false,
                insert_priority: 3,
                extract_priority: 7,
                fuzzy: false,
            },
            filter: StorageFilter::new(
                vec!["minecraft:diamond_sword".to_owned()],
                StorageFilterMode::Allow,
            ),
            redstone: RedstoneMode::Ignore,
        };
        // Exact mode: the plain entry names the plain sword, not the damage-5
        // one, so the damaged sword comes back.
        let mut disks = [drive.apply(Disk::<TestItem>::new(CAPACITY_1K))];
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:diamond_sword#5#", 1)),
            Some(TestItem::new("minecraft:diamond_sword#5#", 1)),
            "exact mode: a plain filter entry does not name a damaged sword"
        );
        assert_eq!(disks[0].total(), 0);
        // Fuzzy mode widens the same entry to the item id; the drive's
        // priorities travel with it.
        let fuzzy = DriveConfig {
            config: StorageConfig {
                fuzzy: true,
                ..drive.config
            },
            filter: drive.filter.clone(),
            redstone: drive.redstone,
        };
        let mut disks = [fuzzy.apply(Disk::<TestItem>::new(CAPACITY_1K))];
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:diamond_sword#5#", 1)),
            None,
            "fuzzy mode: the same entry names every damage of the item"
        );
        assert_eq!(disks[0].total(), 1);
        assert_eq!(disks[0].insert_priority(), 3);
        assert_eq!(disks[0].extract_priority(), 7);
        // The default is upstream's fresh drive: everything passes.
        assert_eq!(
            DriveConfig::default().apply(Disk::<TestItem>::new(4)),
            Disk::<TestItem>::new(4)
        );
    }

    #[test]
    fn a_drive_setting_writes_its_priority_and_filter_mode() {
        let drive = DriveConfig::default();
        // One int is the insert priority; the extract priority stays as it was.
        let drive = drive
            .with_setting("priority", "5", None)
            .expect("priority takes an int");
        assert_eq!(drive.config.insert_priority, 5);
        assert_eq!(drive.config.extract_priority, 0);
        // Two ints set both, in order.
        let drive = drive
            .with_setting("priority", "2", Some("-3"))
            .expect("priority takes two ints");
        assert_eq!(drive.config.insert_priority, 2);
        assert_eq!(drive.config.extract_priority, -3);
        // The filter's mode is the same saved word the filter reads.
        let drive = drive
            .with_setting("filter", "allow", None)
            .expect("filter takes a mode");
        assert_eq!(drive.filter.mode(), StorageFilterMode::Allow);
        let drive = drive
            .with_setting("filter", "block", None)
            .expect("filter takes a mode");
        assert_eq!(drive.filter.mode(), StorageFilterMode::Block);
        // A bad value is refused by name.
        let error = drive
            .with_setting("priority", "many", None)
            .expect_err("a non-integer priority");
        assert!(error.contains("many"), "the error names the value: {error}");
        let error = drive
            .with_setting("filter", "sideways", None)
            .expect_err("an unknown filter mode");
        assert!(
            error.contains("sideways"),
            "the error names the value: {error}"
        );
        // The settings the command already wrote travel the same entry point.
        let drive = drive
            .with_setting("access", "extract", None)
            .and_then(|drive| drive.with_setting("void", "on", None))
            .and_then(|drive| drive.with_setting("fuzzy", "on", None))
            .expect("the pre-existing settings");
        assert_eq!(drive.config.access, AccessMode::Extract);
        assert!(drive.config.void_excess);
        assert!(drive.config.fuzzy);
    }

    #[test]
    fn a_redstone_mode_activates_on_its_signal() {
        // Upstream `RedstoneMode.isActive`: IGNORE always works, HIGH only
        // while powered, LOW only while unpowered.
        assert!(RedstoneMode::Ignore.is_active(false));
        assert!(RedstoneMode::Ignore.is_active(true));
        assert!(!RedstoneMode::High.is_active(false));
        assert!(RedstoneMode::High.is_active(true));
        assert!(RedstoneMode::Low.is_active(false));
        assert!(!RedstoneMode::Low.is_active(true));
        // The saved int is upstream `RedstoneModeSettings` (IGNORE 0, HIGH 1,
        // LOW 2), and an unknown int reads as IGNORE.
        assert_eq!(RedstoneMode::Ignore.saved(), 0);
        assert_eq!(RedstoneMode::High.saved(), 1);
        assert_eq!(RedstoneMode::Low.saved(), 2);
        assert_eq!(RedstoneMode::from_saved(1), RedstoneMode::High);
        assert_eq!(RedstoneMode::from_saved(2), RedstoneMode::Low);
        assert_eq!(RedstoneMode::from_saved(9), RedstoneMode::Ignore);
        // The command words and the readout words are the same three.
        assert_eq!(
            RedstoneMode::from_name("ignore"),
            Some(RedstoneMode::Ignore)
        );
        assert_eq!(RedstoneMode::from_name("high"), Some(RedstoneMode::High));
        assert_eq!(RedstoneMode::from_name("low"), Some(RedstoneMode::Low));
        assert_eq!(RedstoneMode::from_name("sideways"), None);
        assert_eq!(RedstoneMode::High.as_str(), "high");
        // A fresh drive is IGNORE, upstream's default.
        assert_eq!(RedstoneMode::default(), RedstoneMode::Ignore);
    }

    #[test]
    fn a_drive_setting_writes_its_redstone_mode() {
        let drive = DriveConfig::default();
        assert_eq!(drive.redstone, RedstoneMode::Ignore);
        let drive = drive
            .with_setting("redstone", "high", None)
            .expect("a mode");
        assert_eq!(drive.redstone, RedstoneMode::High);
        let drive = drive.with_setting("redstone", "low", None).expect("a mode");
        assert_eq!(drive.redstone, RedstoneMode::Low);
        let drive = drive
            .with_setting("redstone", "ignore", None)
            .expect("a mode");
        assert_eq!(drive.redstone, RedstoneMode::Ignore);
        // An unknown mode is refused by name.
        let error = drive
            .with_setting("redstone", "sideways", None)
            .expect_err("a bad mode");
        assert!(
            error.contains("sideways"),
            "the error names the value: {error}"
        );
        // The mode is its own setting: the storage settings are untouched.
        assert_eq!(drive.config, StorageConfig::default());
    }

    #[test]
    fn a_grid_setting_writes_its_redstone_mode() {
        let grid = GridConfig::default();
        // A fresh grid is IGNORE, upstream's default on every network block.
        assert_eq!(grid.redstone, RedstoneMode::Ignore);
        let grid = grid.with_redstone("high").expect("a mode");
        assert_eq!(grid.redstone, RedstoneMode::High);
        let grid = grid.with_redstone("low").expect("a mode");
        assert_eq!(grid.redstone, RedstoneMode::Low);
        let grid = grid.with_redstone("ignore").expect("a mode");
        assert_eq!(grid.redstone, RedstoneMode::Ignore);
        // An unknown mode is refused by name.
        assert_eq!(
            grid.with_redstone("sideways"),
            Err("Unknown redstone mode sideways: use ignore, high or low.".to_owned())
        );
    }

    #[test]
    fn a_storage_block_setting_writes_its_redstone_mode() {
        let config = StorageBlockConfig::default();
        // A fresh block is IGNORE, upstream's default on every network block.
        assert_eq!(config.redstone, RedstoneMode::Ignore);
        let config = config.with_redstone("high").expect("a mode");
        assert_eq!(config.redstone, RedstoneMode::High);
        // The mode gates the block's work: HIGH only works powered...
        assert!(
            !config.is_active(false),
            "HIGH is inactive without a signal"
        );
        assert!(config.is_active(true), "HIGH is active with a signal");
        let config = config.with_redstone("low").expect("a mode");
        assert_eq!(config.redstone, RedstoneMode::Low);
        // ...and LOW is the inverse on the same input.
        assert!(config.is_active(false), "LOW is active without a signal");
        assert!(!config.is_active(true), "LOW is inactive with a signal");
        let config = config.with_redstone("ignore").expect("a mode");
        assert_eq!(config.redstone, RedstoneMode::Ignore);
        assert!(config.is_active(false) && config.is_active(true));
        // An unknown mode is refused by name.
        assert_eq!(
            config.with_redstone("sideways"),
            Err("Unknown redstone mode sideways: use ignore, high or low.".to_owned())
        );
        // The redstone write keeps the storage settings.
        let config = StorageBlockConfig {
            storage: StorageConfig {
                access: AccessMode::Extract,
                ..StorageConfig::default()
            },
            ..StorageBlockConfig::default()
        };
        assert_eq!(
            config.with_redstone("high").expect("a mode").storage.access,
            AccessMode::Extract
        );
    }

    /// A filter's entries as plain words, for assertions.
    fn entry_words(filter: &StorageFilter) -> Vec<&str> {
        filter.entries().iter().map(String::as_str).collect()
    }

    #[test]
    fn a_filter_entry_is_added_read_back_and_removed() {
        let filter = StorageFilter::default()
            .with_entry("minecraft:emerald")
            .expect("an entry is added");
        assert_eq!(entry_words(&filter), ["minecraft:emerald"]);
        let filter = filter
            .with_entry("minecraft:gold_ingot")
            .expect("a second entry");
        assert_eq!(
            entry_words(&filter),
            ["minecraft:emerald", "minecraft:gold_ingot"]
        );
        // The same entry twice is one entry: matching is by name, so a second
        // copy buys nothing and must not spend one of the nine slots.
        let filter = filter
            .with_entry("minecraft:emerald")
            .expect("a duplicate entry");
        assert_eq!(
            entry_words(&filter),
            ["minecraft:emerald", "minecraft:gold_ingot"]
        );
        let filter = filter.without_entry("minecraft:emerald");
        assert_eq!(entry_words(&filter), ["minecraft:gold_ingot"]);
        // An entry it does not name leaves the filter alone.
        assert_eq!(
            entry_words(&filter.clone().without_entry("minecraft:diamond")),
            ["minecraft:gold_ingot"]
        );
        // Clearing keeps the mode: the mode is the other filter setting.
        let filter = filter.with_mode(StorageFilterMode::Allow).cleared();
        assert!(filter.entries().is_empty());
        assert_eq!(filter.mode(), StorageFilterMode::Allow);
    }

    #[test]
    fn a_tenth_filter_entry_is_refused_naming_the_nine_entry_cap() {
        let mut filter = StorageFilter::default();
        for index in 0..STORAGE_FILTER_ENTRIES {
            filter = filter
                .with_entry(&format!("minecraft:item_{index}"))
                .expect("the first nine entries fit");
        }
        assert_eq!(filter.entries().len(), STORAGE_FILTER_ENTRIES);
        let error = filter
            .with_entry("minecraft:netherite_ingot")
            .expect_err("a tenth entry");
        assert!(
            error.contains(&STORAGE_FILTER_ENTRIES.to_string()),
            "the refusal names the cap: {error}"
        );
    }

    #[test]
    fn a_filter_entry_needs_a_name() {
        let error = StorageFilter::default()
            .with_entry("   ")
            .expect_err("an empty entry");
        assert!(
            error.contains("resource"),
            "the refusal says what is missing: {error}"
        );
    }

    #[test]
    fn a_drive_filter_setting_adds_removes_and_clears_its_entries() {
        let drive = DriveConfig::default()
            .with_setting("filter", "add", Some("minecraft:emerald"))
            .expect("filter add");
        assert_eq!(entry_words(&drive.filter), ["minecraft:emerald"]);
        let drive = drive
            .with_setting("filter", "add", Some("minecraft:gold_ingot"))
            .expect("a second add");
        assert_eq!(
            entry_words(&drive.filter),
            ["minecraft:emerald", "minecraft:gold_ingot"]
        );
        let drive = drive
            .with_setting("filter", "remove", Some("minecraft:emerald"))
            .expect("filter remove");
        assert_eq!(entry_words(&drive.filter), ["minecraft:gold_ingot"]);
        let drive = drive
            .with_setting("filter", "clear", None)
            .expect("filter clear");
        assert!(drive.filter.entries().is_empty());
        // The mode is a separate setting and was never touched.
        assert_eq!(drive.filter.mode(), StorageFilterMode::Block);
        // `add` without a resource is refused with its usage.
        let error = drive
            .with_setting("filter", "add", None)
            .expect_err("no resource");
        assert!(
            error.contains("add"),
            "the refusal names the usage: {error}"
        );
    }

    // --- a network of disks ------------------------------------------------

    /// A resource whose stack cannot hold zero items, exactly as the game's
    /// `ItemStack` cannot (`set_count(0)` answers `Empty` and leaves the count
    /// alone). The runtime must never build a zero stack to say "nothing is
    /// left over": the amount a disk took is a count, not a stack.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct ClampedItem {
        id: &'static str,
        count: u32,
    }

    impl Stored for ClampedItem {
        fn key(&self) -> String {
            self.id.to_owned()
        }

        fn count(&self) -> u32 {
            self.count
        }

        fn with_count(&self, count: u32) -> Self {
            ClampedItem {
                id: self.id,
                count: count.max(1),
            }
        }
    }

    #[test]
    fn a_stack_the_disk_took_entirely_leaves_nothing_over() {
        let mut disks = [Disk::new(CAPACITY_1K)];
        let left = insert(
            &mut disks,
            ClampedItem {
                id: "minecraft:dirt",
                count: 64,
            },
        );
        assert!(left.is_none(), "a deposit the disk took leaves nothing");
        assert_eq!(disks[0].total(), 64);
    }

    #[test]
    fn inserting_uses_one_disk_that_fits_the_whole_stack() {
        let mut disks = [disk_with("minecraft:stone", 1000), Disk::new(CAPACITY_1K)];
        let leftover = insert(&mut disks, TestItem::new("minecraft:dirt", 64));
        assert!(leftover.is_none());
        assert_eq!(
            disks[0].amount("minecraft:dirt"),
            0,
            "the full disk is skipped"
        );
        assert_eq!(disks[1].amount("minecraft:dirt"), 64);
    }

    #[test]
    fn inserting_refuses_when_no_disk_has_room() {
        let mut disks = [disk_with("minecraft:stone", CAPACITY_1K as u32)];
        let leftover = insert(&mut disks, TestItem::new("minecraft:dirt", 1));
        assert_eq!(
            leftover.expect("refused").count(),
            1,
            "a full network answers the whole stack"
        );
        assert_eq!(disks[0].total(), 1024);
    }

    #[test]
    fn extraction_crosses_disks_and_stops_when_short() {
        let mut disks = [
            disk_with("minecraft:diamond", 10),
            disk_with("minecraft:diamond", 10),
        ];
        let taken = extract(&mut disks, "minecraft:diamond", 64).expect("held");
        assert_eq!(taken.count(), 20);
        assert_eq!(amount(&disks, "minecraft:diamond"), 0);
        assert!(extract(&mut disks, "minecraft:diamond", 1).is_none());
    }

    #[test]
    fn aggregation_sums_a_resource_over_disks() {
        let disks = [
            disk_with("minecraft:diamond", 10),
            disk_with("minecraft:diamond", 5),
            disk_with("minecraft:gold_ingot", 3),
        ];
        let mut all = aggregate(&disks);
        all.sort_by_key(|entry| entry.id);
        assert_eq!(
            all,
            vec![
                TestItem::new("minecraft:diamond", 15),
                TestItem::new("minecraft:gold_ingot", 3)
            ]
        );
        assert_eq!(amount(&disks, "minecraft:diamond"), 15);
    }

    // --- the grid's view ---------------------------------------------------

    #[test]
    fn the_view_sorts_by_amount_and_then_id() {
        let disks = [
            disk_with("minecraft:diamond", 10),
            disk_with("minecraft:gold_ingot", 10),
            disk_with("minecraft:dirt", 5),
        ];
        let view = view(&disks, "", GRID_SLOTS, stack_of);
        assert_eq!(
            view,
            vec![
                TestItem::new("minecraft:dirt", 5),
                TestItem::new("minecraft:diamond", 10),
                TestItem::new("minecraft:gold_ingot", 10)
            ]
        );
    }

    #[test]
    fn the_view_sorts_by_the_chosen_field_and_direction() {
        fn order(field: SortField, direction: SortDirection) -> SortOrder {
            SortOrder { field, direction }
        }
        let disks = [
            disk_with("minecraft:dirt", 5),
            disk_with("minecraft:diamond", 10),
            disk_with("minecraft:gold_ingot", 10),
        ];
        let ids = |sort: SortOrder| -> Vec<&'static str> {
            view_sorted_with(&disks, &[], "", sort, GRID_SLOTS, stack_of, |_| Vec::new())
                .iter()
                .map(|entry| entry.id)
                .collect()
        };
        assert_eq!(
            ids(SortOrder::default()),
            vec![
                "minecraft:dirt",
                "minecraft:diamond",
                "minecraft:gold_ingot"
            ],
            "the default is upstream's quantity ascending, equal amounts by id"
        );
        assert_eq!(
            ids(order(SortField::Quantity, SortDirection::Descending)),
            vec![
                "minecraft:gold_ingot",
                "minecraft:diamond",
                "minecraft:dirt"
            ],
            "quantity descending: the largest first, the id tie reversed with it"
        );
        assert_eq!(
            ids(order(SortField::Name, SortDirection::Ascending)),
            vec![
                "minecraft:diamond",
                "minecraft:dirt",
                "minecraft:gold_ingot"
            ],
            "name: the id's own path"
        );
        assert_eq!(
            ids(order(SortField::Id, SortDirection::Ascending)),
            vec![
                "minecraft:diamond",
                "minecraft:dirt",
                "minecraft:gold_ingot"
            ],
            "id: the whole key"
        );
        // Name and id differ once the namespaces differ: the id orders by the
        // namespace first, the name by the resource's own name.
        let two = [disk_with("aaa:zebra", 1), disk_with("zzz:apple", 1)];
        let ids = |sort: SortOrder| -> Vec<&'static str> {
            view_sorted_with(&two, &[], "", sort, GRID_SLOTS, stack_of, |_| Vec::new())
                .iter()
                .map(|entry| entry.id)
                .collect()
        };
        assert_eq!(
            ids(order(SortField::Id, SortDirection::Ascending)),
            vec!["aaa:zebra", "zzz:apple"]
        );
        assert_eq!(
            ids(order(SortField::Name, SortDirection::Ascending)),
            vec!["zzz:apple", "aaa:zebra"]
        );
    }

    #[test]
    fn the_last_modified_order_lists_the_newest_change_first() {
        let mut older = disk_with("minecraft:gold_ingot", 3);
        older.set_times(vec![("minecraft:gold_ingot".to_owned(), 5)]);
        let mut newer = disk_with("minecraft:diamond", 5);
        newer.set_times(vec![("minecraft:diamond".to_owned(), 9)]);
        let disks = [older, newer];
        let ids = |sort: SortOrder| -> Vec<&'static str> {
            view_sorted_with(&disks, &[], "", sort, GRID_SLOTS, stack_of, |_| Vec::new())
                .iter()
                .map(|entry| entry.id)
                .collect()
        };
        assert_eq!(
            ids(SortOrder::parse("last_modified", None).expect("a known field")),
            vec!["minecraft:diamond", "minecraft:gold_ingot"],
            "the newest change first"
        );
        assert_eq!(
            ids(SortOrder::parse("last_modified", Some("asc")).expect("a known field")),
            vec!["minecraft:gold_ingot", "minecraft:diamond"],
            "ascending is the oldest first"
        );
    }

    #[test]
    fn an_old_disk_without_times_sorts_by_id_under_last_modified() {
        let disks = [
            disk_with("minecraft:gold_ingot", 3),
            disk_with("minecraft:diamond", 5),
        ];
        let sort = SortOrder::parse("last_modified", Some("asc")).expect("a known field");
        let ids: Vec<&str> =
            view_sorted_with(&disks, &[], "", sort, GRID_SLOTS, stack_of, |_| Vec::new())
                .iter()
                .map(|entry| entry.id)
                .collect();
        assert_eq!(
            ids,
            vec!["minecraft:diamond", "minecraft:gold_ingot"],
            "zero times tie, and the id breaks the tie"
        );
    }

    #[test]
    fn one_resource_on_two_disks_reads_its_latest_time() {
        let mut first = disk_with("minecraft:gold_ingot", 3);
        first.set_times(vec![("minecraft:gold_ingot".to_owned(), 5)]);
        let mut second = disk_with("minecraft:gold_ingot", 4);
        second.set_times(vec![("minecraft:gold_ingot".to_owned(), 9)]);
        assert_eq!(
            aggregate_times(&[first, second]),
            vec![("minecraft:gold_ingot".to_owned(), 9)],
            "the latest change wins, as upstream's composite answers the maximum"
        );
    }

    #[test]
    fn a_sort_order_is_parsed_from_the_command_words() {
        fn order(field: SortField, direction: SortDirection) -> SortOrder {
            SortOrder { field, direction }
        }
        assert_eq!(SortOrder::parse("quantity", None), Ok(SortOrder::default()));
        assert_eq!(
            SortOrder::parse("id", Some("desc")),
            Ok(order(SortField::Id, SortDirection::Descending))
        );
        assert_eq!(
            SortOrder::parse("name", Some("ascending")),
            Ok(order(SortField::Name, SortDirection::Ascending))
        );
        assert_eq!(
            SortOrder::parse("nope", None),
            Err(SortError::UnknownField("nope".to_owned())),
            "an unknown field is refused naming it"
        );
        assert_eq!(
            SortOrder::parse("quantity", Some("sideways")),
            Err(SortError::UnknownDirection("sideways".to_owned()))
        );
        assert_eq!(
            SortOrder::parse("last_modified", None),
            Ok(order(SortField::LastModified, SortDirection::Descending)),
            "upstream's fourth field is tracked now: the newest change first by default"
        );
        assert_eq!(
            SortOrder::parse("last_modified", Some("asc")),
            Ok(order(SortField::LastModified, SortDirection::Ascending)),
            "the direction is still spelled when asked for"
        );
        assert_eq!(SortOrder::default().label(), "quantity ascending");
        assert_eq!(
            order(SortField::LastModified, SortDirection::Descending).label(),
            "last_modified descending"
        );
    }

    #[test]
    fn a_page_moves_the_window_over_the_sorted_view() {
        let disks = [
            disk_with("minecraft:dirt", 1),
            disk_with("minecraft:diamond", 2),
            disk_with("minecraft:gold_ingot", 3),
        ];
        let page = |page: Page| -> (Vec<&'static str>, usize) {
            let view = view_paged_with(
                &disks,
                &[],
                "",
                SortOrder::default(),
                GridView::default(),
                page,
                2,
                stack_of,
                |_| Vec::new(),
            );
            (
                view.entries.iter().map(|entry| entry.id).collect(),
                view.total,
            )
        };
        assert_eq!(
            page(Page::FIRST),
            (vec!["minecraft:dirt", "minecraft:diamond"], 3),
            "the first page is the first slot's worth, the whole view behind it"
        );
        assert_eq!(
            page(Page::new(1)),
            (vec!["minecraft:gold_ingot"], 3),
            "the second page is the rest, not the first window again"
        );
    }

    #[test]
    fn a_page_past_the_view_is_refused_naming_the_page_count() {
        assert_eq!(Page::count(3, 2), 2);
        assert_eq!(Page::new(1).checked(3, 2), Ok(Page::new(1)));
        assert_eq!(
            Page::new(2).checked(3, 2),
            Err(PageError::OutOfRange { page: 2, pages: 2 }),
            "an out-of-range page is refused naming the page count"
        );
        assert_eq!(Page::count(0, 54), 1, "an empty view still has a page");
        assert_eq!(
            Page::new(1).checked(0, 54),
            Err(PageError::OutOfRange { page: 1, pages: 1 })
        );
    }

    #[test]
    fn the_last_page_clips_at_the_end_of_the_view() {
        // 55 entries over 54 slots: the first page is 54, the second one entry.
        assert_eq!(Page::new(0).window(55, 54), 0..54);
        assert_eq!(Page::new(1).window(55, 54), 54..55);
        assert_eq!(Page::count(55, 54), 2);
        assert_eq!(
            Page::new(2).checked(55, 54),
            Err(PageError::OutOfRange { page: 2, pages: 2 })
        );
    }

    #[test]
    fn a_view_type_accepts_by_craftability() {
        // Upstream's GridViewType.accepts: ALL takes everything, the other two
        // split on the resource's autocraftable flag.
        assert!(ViewType::All.accepts(false));
        assert!(ViewType::All.accepts(true));
        assert!(ViewType::NonAutocraftable.accepts(false));
        assert!(!ViewType::NonAutocraftable.accepts(true));
        assert!(ViewType::Autocraftable.accepts(true));
        assert!(!ViewType::Autocraftable.accepts(false));
        // The filter is the same split as its own toggle.
        assert!(AutocraftableFilter::Off.accepts(false));
        assert!(AutocraftableFilter::Off.accepts(true));
        assert!(!AutocraftableFilter::On.accepts(false));
        assert!(AutocraftableFilter::On.accepts(true));
        // Both settings together (upstream's andFilter).
        assert!(GridView::default().accepts(false));
        assert!(GridView::default().accepts(true));
        assert!(
            !GridView {
                view: ViewType::Autocraftable,
                ..GridView::default()
            }
            .accepts(false)
        );
        assert!(
            !GridView {
                filter: AutocraftableFilter::On,
                ..GridView::default()
            }
            .accepts(false)
        );
    }

    #[test]
    fn a_view_type_is_parsed_from_the_command_words() {
        assert_eq!(ViewType::from_name("all"), Ok(ViewType::All));
        assert_eq!(
            ViewType::from_name("storable"),
            Ok(ViewType::NonAutocraftable)
        );
        assert_eq!(
            ViewType::from_name("non_autocraftable"),
            Ok(ViewType::NonAutocraftable)
        );
        assert_eq!(
            ViewType::from_name("craftable"),
            Err(ViewError::NoAutocraftingSystem),
            "the craftable view needs a pattern and a crafting queue"
        );
        assert_eq!(
            ViewType::from_name("autocraftable"),
            Err(ViewError::NoAutocraftingSystem)
        );
        assert_eq!(
            ViewType::from_name("nope"),
            Err(ViewError::UnknownView("nope".to_owned())),
            "an unknown view is refused naming it"
        );
        assert_eq!(ViewType::default(), ViewType::All);
        assert_eq!(ViewType::All.as_str(), "all");
        assert_eq!(ViewType::NonAutocraftable.as_str(), "storable");
        assert_eq!(ViewType::Autocraftable.as_str(), "craftable");
        assert_eq!(GridView::default().label(), "view all, filter off");
    }

    #[test]
    fn the_autocraftable_filter_is_parsed_and_refuses_on() {
        assert_eq!(
            AutocraftableFilter::parse(None, "off"),
            Ok(AutocraftableFilter::Off)
        );
        assert_eq!(
            AutocraftableFilter::parse(Some("autocraftable"), "off"),
            Ok(AutocraftableFilter::Off)
        );
        assert_eq!(
            AutocraftableFilter::parse(None, "on"),
            Err(ViewError::NoAutocraftingSystem),
            "on would list only what cannot exist here"
        );
        assert_eq!(
            AutocraftableFilter::parse(Some("autocraftable"), "on"),
            Err(ViewError::NoAutocraftingSystem)
        );
        assert_eq!(
            AutocraftableFilter::parse(Some("nope"), "off"),
            Err(ViewError::UnknownFilter("nope".to_owned()))
        );
        assert_eq!(
            AutocraftableFilter::parse(None, "sideways"),
            Err(ViewError::UnknownFilterValue("sideways".to_owned()))
        );
        assert_eq!(AutocraftableFilter::default(), AutocraftableFilter::Off);
        assert_eq!(AutocraftableFilter::Off.as_str(), "off");
    }

    #[test]
    fn a_craftable_view_lists_nothing_without_autocrafting() {
        let disks = [
            disk_with("minecraft:gold_ingot", 3),
            disk_with("minecraft:diamond", 5),
        ];
        let ids = |grid: GridView| -> Vec<&'static str> {
            view_paged_with(
                &disks,
                &[],
                "",
                SortOrder::default(),
                grid,
                Page::FIRST,
                GRID_SLOTS,
                stack_of,
                |_| Vec::new(),
            )
            .entries
            .iter()
            .map(|entry| entry.id)
            .collect()
        };
        let both = vec!["minecraft:gold_ingot", "minecraft:diamond"];
        assert_eq!(
            ids(GridView::default()),
            both,
            "the default view lists both"
        );
        assert_eq!(
            ids(GridView {
                view: ViewType::NonAutocraftable,
                ..GridView::default()
            }),
            both,
            "nothing is autocraftable, so the storable view lists both too"
        );
        assert_eq!(
            ids(GridView {
                view: ViewType::Autocraftable,
                ..GridView::default()
            }),
            Vec::<&str>::new(),
            "the craftable view has nothing to list"
        );
        assert_eq!(
            ids(GridView {
                filter: AutocraftableFilter::On,
                ..GridView::default()
            }),
            Vec::<&str>::new(),
            "nor has the autocraftable filter"
        );
    }

    #[test]
    fn a_second_grid_cannot_show_what_the_first_already_shows() {
        // Two grids on one network: the first shows all 10 diamonds.
        let disks = [disk_with("minecraft:diamond", 10)];
        let held = [("minecraft:diamond".to_string(), 10)];
        assert!(
            view_with(&disks, &held, "", GRID_SLOTS, stack_of, |_| Vec::new()).is_empty(),
            "nothing is left to promise the second grid"
        );
        // A partial promise leaves the rest visible.
        let held = [("minecraft:diamond".to_string(), 4)];
        assert_eq!(
            view_with(&disks, &held, "", GRID_SLOTS, stack_of, |_| Vec::new()),
            vec![TestItem::new("minecraft:diamond", 6)]
        );
        // Another resource's promise does not touch this one.
        let held = [("minecraft:dirt".to_string(), 64)];
        assert_eq!(
            view_with(&disks, &held, "", GRID_SLOTS, stack_of, |_| Vec::new()),
            vec![TestItem::new("minecraft:diamond", 10)]
        );
    }

    // --- the promise table -------------------------------------------------

    /// A view key in the End, showing the network whose controller is at
    /// `network`.
    fn place_at(network: [i32; 3], pos: [i32; 3]) -> ViewKey {
        ViewKey::new("minecraft:the_end", Some(network), Place::Grid(pos))
    }

    #[test]
    fn two_grids_of_one_network_never_show_the_same_items() {
        let gold = vec![("minecraft:gold_ingot".to_string(), 3)];
        let mut promises = Promises::default();
        promises.record(place_at([40, 64, 0], [43, 64, 0]), gold.clone());
        assert_eq!(
            promises.promised_elsewhere(&place_at([40, 64, 0], [42, 65, 0])),
            gold,
            "the second grid of the same network sets the first one's 3 gold aside"
        );
        assert_eq!(
            promises.promised_elsewhere(&ViewKey::new(
                "minecraft:overworld",
                Some([40, 64, 0]),
                Place::Grid([43, 64, 0])
            )),
            Vec::new(),
            "another dimension's grid is untouched"
        );
    }

    #[test]
    fn two_networks_in_one_dimension_do_not_hide_each_others_stock() {
        // Network A's grid at 43,64,0 (controller 40,64,0) and network B's grid
        // at 50,64,0 (controller 48,64,0), both in the End and both holding 3
        // gold: each must show its own 3.
        let gold = vec![("minecraft:gold_ingot".to_string(), 3)];
        let mut promises = Promises::default();
        promises.record(place_at([40, 64, 0], [43, 64, 0]), gold.clone());
        assert_eq!(
            promises.promised_elsewhere(&place_at([48, 64, 0], [50, 64, 0])),
            Vec::new(),
            "a grid of another network in the same dimension shows its own 3 gold"
        );
        // The same grid asked again still sees what the other views of *its*
        // network promise, so the scoping did not drop the rule.
        promises.record(place_at([48, 64, 0], [51, 65, 0]), gold.clone());
        assert_eq!(
            promises.promised_elsewhere(&place_at([48, 64, 0], [50, 64, 0])),
            gold,
            "network B's first grid sets the second one's 3 gold aside"
        );
        assert_eq!(
            promises.promised_elsewhere(&place_at([40, 64, 0], [43, 64, 0])),
            Vec::new(),
            "and network A's grid is still unaffected by B's two views"
        );
    }

    #[test]
    fn a_networks_root_is_its_controller_wherever_the_fill_started() {
        // controller - cable - grid, entered from either end.
        let at = |pos: [i32; 3]| match pos {
            [0, 0, 0] => Some(Node::plain(Kind::Controller)),
            [1, 0, 0] | [2, 0, 0] => Some(Node::plain(Kind::Cable)),
            _ => None,
        };
        let left = network([0, 0, 0], at);
        let right = network([2, 0, 0], at);
        assert_eq!(left.anchor(), Some([0, 0, 0]));
        assert_eq!(
            right.anchor(),
            left.anchor(),
            "the fill's start is not identity"
        );
        // A cable alone has no controller, so it has no root.
        let loose = network([10, 0, 0], |pos| {
            (pos == [10, 0, 0]).then(|| Node::plain(Kind::Cable))
        });
        assert_eq!(loose.anchor(), None);
        assert!(!loose.online());
    }

    #[test]
    fn the_view_caps_a_slot_to_one_stack_but_keeps_the_total() {
        let disks = [disk_with("minecraft:diamond", 100)];
        let view = view(&disks, "", GRID_SLOTS, stack_of);
        assert_eq!(view, vec![TestItem::new("minecraft:diamond", 64)]);
        assert_eq!(amount(&disks, "minecraft:diamond"), 100);
    }

    #[test]
    fn the_search_is_a_case_insensitive_substring_of_the_id() {
        let disks = [
            disk_with("minecraft:diamond", 10),
            disk_with("minecraft:diamond_block", 1),
            disk_with("refinedstorage:1k_storage_disk", 1),
        ];
        let ids: Vec<&str> = view(&disks, "DIAMOND", GRID_SLOTS, stack_of)
            .iter()
            .map(|entry| entry.id)
            .collect();
        assert_eq!(
            ids,
            vec!["minecraft:diamond_block", "minecraft:diamond"],
            "smallest amount first, `_block` sorts before the bare id"
        );
        assert!(
            view(&disks, "storage", GRID_SLOTS, stack_of)
                .iter()
                .all(|entry| entry.id.contains("storage"))
        );
        assert!(view(&disks, "nothing_matches", GRID_SLOTS, stack_of).is_empty());
        assert!(
            matches("minecraft:diamond", "  "),
            "an empty search lists all"
        );
    }

    /// A search query over one resource: `tags` is the names its item tags
    /// answer.
    fn search(query: &str, key: &str, amount: u32, tags: &[&str]) -> bool {
        Query::parse(query).matches(key, amount, |_| {
            tags.iter().map(|tag| (*tag).to_owned()).collect()
        })
    }

    #[test]
    fn the_search_query_carries_upstreams_language() {
        // An empty query lists everything (upstream's `parse` answers true).
        for query in ["", "   "] {
            assert!(
                search(query, "minecraft:dirt", 1, &[]),
                "{query:?} lists all"
            );
        }
        // A literal is a case-insensitive substring of the id.
        for query in ["dirt", "Dirt", "DiRt", "Di", "irt"] {
            assert!(
                search(query, "minecraft:dirt", 1, &[]),
                "{query} matches dirt"
            );
        }
        assert!(!search("dirt", "minecraft:glass", 1, &[]));
        // Adjacent terms are an implicit AND.
        assert!(search("DirT di RT", "minecraft:dirt", 1, &[]));
        assert!(!search("dirt glass", "minecraft:dirt", 1, &[]));
        // `&&` and `||`, with `&&` binding tighter.
        assert!(search("dirt && minecraft", "minecraft:dirt", 1, &[]));
        assert!(search("dir || glass", "minecraft:glass", 1, &[]));
        assert!(!search("dir || stone", "minecraft:glass", 1, &[]));
        assert!(
            search("stone || dirt mine", "minecraft:dirt", 1, &[]),
            "&& binds tighter than ||"
        );
        assert!(
            search("stone || dirt mine", "minecraft:stone", 1, &[]),
            "&& binds tighter: stone matches the first branch alone, while (stone || dirt) && mine would not"
        );
        assert!(!search("stone || dirt mine", "minecraft:glass", 1, &[]));
        // `!` negates the term after it.
        assert!(!search("!stone", "minecraft:stone", 1, &[]));
        assert!(search("!stone", "minecraft:dirt", 1, &[]));
        assert!(!search("!(stone || dirt)", "minecraft:dirt", 1, &[]));
        assert!(search("!(stone || dirt)", "minecraft:glass", 1, &[]));
        // `@` names the mod: the id's namespace (upstream also matches the mod
        // name, which this pin cannot read).
        assert!(search("@minecraft", "minecraft:dirt", 1, &[]));
        assert!(search("@ReFiNe", "refinedstorage:grid", 1, &[]));
        assert!(!search("@minecraft", "refinedstorage:grid", 1, &[]));
        // `#` matches any tag name as a substring, as upstream's attribute
        // match does (`#water` matches `underwater`).
        assert!(search(
            "#underwater",
            "minecraft:sponge",
            1,
            &["underwater", "unrelated"]
        ));
        assert!(search("#UnDerWate", "minecraft:sponge", 1, &["underwater"]));
        assert!(search("#water", "minecraft:sponge", 1, &["underwater"]));
        assert!(search(
            "#unrelated",
            "minecraft:sponge",
            1,
            &["underwater", "unrelated"]
        ));
        assert!(!search(
            "#underwater",
            "minecraft:dirt",
            1,
            &["transparent"]
        ));
        // A quoted literal is one term: its space is searched, not split.
        assert!(
            !search("\"gold ingot\"", "minecraft:gold_ingot", 1, &[]),
            "the id has an underscore"
        );
        assert!(
            search("gold ingot", "minecraft:gold_ingot", 1, &[]),
            "two terms, both substrings"
        );
        assert!(search("\"gold_ing\"", "minecraft:gold_ingot", 1, &[]));
        // Count comparisons test the resource's amount.
        assert!(search(">5", "minecraft:glass", 6, &[]));
        assert!(!search(">5", "minecraft:glass", 5, &[]));
        assert!(!search(">=5", "minecraft:glass", 4, &[]));
        assert!(search(">=5", "minecraft:glass", 5, &[]));
        assert!(search("<5", "minecraft:glass", 4, &[]));
        assert!(!search("<5", "minecraft:glass", 5, &[]));
        assert!(search("<=5", "minecraft:glass", 5, &[]));
        assert!(!search("<=5", "minecraft:glass", 6, &[]));
        assert!(search("=5", "minecraft:glass", 5, &[]));
        assert!(!search("=5", "minecraft:glass", 6, &[]));
        // A term and a count are an implicit AND (upstream's own example).
        assert!(search("@minecraft >5", "minecraft:dirt", 6, &[]));
        assert!(!search("@minecraft >5", "minecraft:dirt", 5, &[]));
        assert!(!search("@minecraft >5", "refinedstorage:grid", 6, &[]));
        // `$` (the tooltip attribute) is blocked: no server-side tooltip source.
        assert!(!search("$anything", "minecraft:dirt", 1, &[]));
    }

    #[test]
    fn the_view_shows_at_most_the_slots_it_has() {
        let mut disks = vec![Disk::new(CAPACITY_1K * 4)];
        for index in 0..GRID_SLOTS + 5 {
            let id: &'static str = Box::leak(format!("test:item{index}").into_boxed_str());
            disks[0].insert(TestItem::new(id, 1));
        }
        assert_eq!(view(&disks, "", GRID_SLOTS, stack_of).len(), GRID_SLOTS);
        assert_eq!(view(&disks, "", 10, stack_of).len(), 10);
    }

    // --- grid slot reconciliation -----------------------------------------

    #[test]
    fn taking_a_view_stack_withdraws_it_from_the_network() {
        let before = [Some(TestItem::new("minecraft:diamond", 64))];
        let after = [None];
        assert_eq!(
            deltas(&before, &after, &[false]),
            vec![Delta::Withdraw {
                slot: 0,
                stack: TestItem::new("minecraft:diamond", 64)
            }]
        );
    }

    #[test]
    fn a_partial_take_withdraws_only_the_difference() {
        let before = [Some(TestItem::new("minecraft:diamond", 64))];
        let after = [Some(TestItem::new("minecraft:diamond", 4))];
        assert_eq!(
            deltas(&before, &after, &[false]),
            vec![Delta::Withdraw {
                slot: 0,
                stack: TestItem::new("minecraft:diamond", 60)
            }]
        );
    }

    #[test]
    fn placing_a_stack_into_an_empty_view_slot_deposits_it() {
        let before = [None];
        let after = [Some(TestItem::new("minecraft:dirt", 10))];
        assert_eq!(
            deltas(&before, &after, &[false]),
            vec![Delta::Deposit {
                slot: 0,
                stack: TestItem::new("minecraft:dirt", 10)
            }]
        );
    }

    #[test]
    fn adding_to_a_view_stack_deposits_the_difference() {
        let before = [Some(TestItem::new("minecraft:dirt", 10))];
        let after = [Some(TestItem::new("minecraft:dirt", 12))];
        assert_eq!(
            deltas(&before, &after, &[false]),
            vec![Delta::Deposit {
                slot: 0,
                stack: TestItem::new("minecraft:dirt", 2)
            }]
        );
    }

    #[test]
    fn swapping_a_view_stack_withdraws_then_deposits() {
        let before = [Some(TestItem::new("minecraft:diamond", 3))];
        let after = [Some(TestItem::new("minecraft:dirt", 5))];
        assert_eq!(
            deltas(&before, &after, &[false]),
            vec![
                Delta::Withdraw {
                    slot: 0,
                    stack: TestItem::new("minecraft:diamond", 3)
                },
                Delta::Deposit {
                    slot: 0,
                    stack: TestItem::new("minecraft:dirt", 5)
                }
            ]
        );
    }

    #[test]
    fn an_unchanged_slot_is_no_work() {
        let before = [Some(TestItem::new("minecraft:diamond", 64)), None];
        let after = before.clone();
        assert!(deltas(&before, &after, &[false, false]).is_empty());
    }

    #[test]
    fn a_slot_the_network_could_not_take_is_the_player_s() {
        let before = [Some(TestItem::new("minecraft:dirt", 10))];
        let after = [None];
        assert!(
            deltas(&before, &after, &[true]).is_empty(),
            "emptying an owned slot does not take dirt off the network"
        );
    }

    #[test]
    fn a_fresh_grid_with_items_but_no_memory_does_not_deposit_them() {
        // The first tick after a load passes an empty `before`: the view is
        // rebuilt rather than deposited, so the caller must not use `deltas`
        // then. This pins the contract: equal-length slices only.
        let before: [Option<TestItem>; 0] = [];
        let after = [Some(TestItem::new("minecraft:dirt", 10))];
        assert_eq!(
            deltas(&before, &after, &[]),
            vec![Delta::Deposit {
                slot: 0,
                stack: TestItem::new("minecraft:dirt", 10)
            }],
            "an empty `before` is a deposit, which is why the glue skips the first tick"
        );
    }

    // --- whole flow --------------------------------------------------------

    #[test]
    fn a_grid_view_round_trip_conserves_items() {
        let mut disks = [disk_with("minecraft:diamond", 100)];
        // The view shows one capped stack.
        let shown = view(&disks, "", GRID_SLOTS, stack_of);
        // The player shift-clicks all 64 out of slot 0.
        let before = [Some(shown[0].clone())];
        let after: [Option<TestItem>; 1] = [None];
        for delta in deltas(&before, &after, &[false]) {
            if let Delta::Withdraw { stack, .. } = delta {
                let taken = extract(&mut disks, &stack.key(), stack.count()).expect("held");
                assert_eq!(taken.count(), 64);
            }
        }
        assert_eq!(amount(&disks, "minecraft:diamond"), 36);
        assert_eq!(view(&disks, "", GRID_SLOTS, stack_of)[0].count(), 36);
        // Depositing 36 back fills the disk to 72.
        let before = [Some(view(&disks, "", GRID_SLOTS, stack_of)[0].clone())];
        let after = [Some(TestItem::new("minecraft:diamond", 72))];
        for delta in deltas(&before, &after, &[false]) {
            if let Delta::Deposit { stack, .. } = delta {
                assert!(insert(&mut disks, stack).is_none());
            }
        }
        assert_eq!(amount(&disks, "minecraft:diamond"), 72);
    }

    // --- the transfer machines (slice 7) ------------------------------------

    fn key(id: &str) -> String {
        id.to_owned()
    }

    #[test]
    fn a_machine_without_speed_upgrades_works_every_nine_ticks() {
        assert_eq!(work_interval(0), WORK_TICK_RATE);
        assert_eq!(work_interval(0), 9);
    }

    #[test]
    fn each_speed_upgrade_shortens_the_work_interval_by_two() {
        assert_eq!(work_interval(1), 7);
        assert_eq!(work_interval(2), 5);
        assert_eq!(work_interval(3), 3);
        assert_eq!(work_interval(4), 1);
    }

    #[test]
    fn a_fifth_speed_upgrade_is_not_counted() {
        // Upstream's container refuses a fifth speed upgrade; a stray count
        // must not make the interval zero (which would divide by zero) or
        // negative.
        assert_eq!(work_interval(5), 1);
        assert_eq!(work_interval(64), 1);
    }

    #[test]
    fn a_work_pass_falls_on_every_interval_th_tick_starting_with_the_first() {
        let interval = work_interval(1); // 7
        let due: Vec<u64> = (0..15).filter(|tick| work_due(*tick, interval)).collect();
        assert_eq!(due, vec![0, 7, 14]);
        let due: Vec<u64> = (0..10)
            .filter(|tick| work_due(*tick, work_interval(4)))
            .collect();
        assert_eq!(due, (0..10).collect::<Vec<u64>>());
    }

    #[test]
    fn a_stack_upgrade_multiplies_one_pass_by_a_stack() {
        assert_eq!(transfer_quota(0), 1);
        assert_eq!(transfer_quota(1), 64);
        // One stack upgrade is all upstream's quota reads; a stray second one
        // does not raise it again.
        assert_eq!(transfer_quota(2), 64);
    }

    #[test]
    fn an_empty_filter_imports_everything() {
        let source = [Some((key("minecraft:stone"), 5))];
        assert_eq!(
            import_plan(&source, &[], 1),
            Some((0, key("minecraft:stone"), 1)),
            "an empty BLOCK filter blocks nothing"
        );
    }

    #[test]
    fn a_filter_imports_everything_but_what_it_names() {
        let source = [
            Some((key("minecraft:stone"), 5)),
            Some((key("minecraft:gold_ingot"), 4)),
        ];
        assert_eq!(
            import_plan(&source, &[key("minecraft:stone")], 1),
            Some((1, key("minecraft:gold_ingot"), 1)),
            "the named resource is blocked; the next one is taken"
        );
        assert_eq!(
            import_plan(
                &source,
                &[key("minecraft:stone"), key("minecraft:gold_ingot")],
                64
            ),
            None,
            "a filter naming both lets nothing through"
        );
    }

    #[test]
    fn an_import_takes_the_quota_and_no_more_than_the_slot_holds() {
        let source = [None, Some((key("minecraft:stone"), 5))];
        assert_eq!(
            import_plan(&source, &[], 64),
            Some((1, key("minecraft:stone"), 5))
        );
        assert_eq!(
            import_plan(&source, &[], 1),
            Some((1, key("minecraft:stone"), 1))
        );
        // An empty slot is skipped, and an empty source has nothing to take.
        assert_eq!(import_plan(&[None], &[], 1), None);
        assert_eq!(
            import_plan(&[Some((key("minecraft:stone"), 0))], &[], 1),
            None
        );
    }

    #[test]
    fn an_exporter_exports_only_what_its_filter_names() {
        let held = [
            (key("minecraft:stone"), 5),
            (key("minecraft:gold_ingot"), 3),
        ];
        assert_eq!(
            export_plan(&[key("minecraft:gold_ingot")], &held, 1),
            Some((key("minecraft:gold_ingot"), 1))
        );
        assert_eq!(
            export_plan(&[key("minecraft:diamond")], &held, 1),
            None,
            "a filter naming what the network does not hold exports nothing"
        );
    }

    #[test]
    fn an_exporter_without_a_filter_exports_nothing() {
        // Upstream's exporter has one task per filter entry; no entry, no work.
        let held = [(key("minecraft:gold_ingot"), 3)];
        assert_eq!(export_plan(&[], &held, 1), None);
    }

    #[test]
    fn an_export_takes_the_quota_and_no_more_than_the_network_holds() {
        let held = [(key("minecraft:gold_ingot"), 3)];
        assert_eq!(
            export_plan(&[key("minecraft:gold_ingot")], &held, 64),
            Some((key("minecraft:gold_ingot"), 3))
        );
        assert_eq!(
            export_plan(&[key("minecraft:gold_ingot")], &held, 1),
            Some((key("minecraft:gold_ingot"), 1))
        );
    }

    #[test]
    fn the_first_filter_entry_with_stock_wins() {
        let held = [(key("minecraft:gold_ingot"), 3)];
        assert_eq!(
            export_plan(
                &[key("minecraft:diamond"), key("minecraft:gold_ingot")],
                &held,
                1
            ),
            Some((key("minecraft:gold_ingot"), 1)),
            "the first entry with stock is the pass's task"
        );
    }

    #[test]
    fn a_machine_readout_names_its_upgrades_and_interval() {
        assert_eq!(
            machine_readout("Importer", [43, 64, 16], 1, 0, 1),
            "Importer at 43,64,16: 1 speed upgrade, 0 stack upgrades, work interval 7 ticks, 1 filter"
        );
        assert_eq!(
            machine_readout("Exporter", [41, 64, 17], 4, 1, 0),
            "Exporter at 41,64,17: 4 speed upgrades, 1 stack upgrade, work interval 1 tick, 0 filters"
        );
    }

    // --- the network's energy (slice 8) ------------------------------------

    #[test]
    fn a_transmitter_charges_sixteen_fe_a_tick() {
        assert_eq!(usage(Kind::WirelessTransmitter, Fit::default(), 0), 16);
    }

    #[test]
    fn each_range_upgrade_adds_eight_fe_to_the_transmitters_charge() {
        let fit = |range| Fit {
            range,
            ..Fit::default()
        };
        assert_eq!(usage(Kind::WirelessTransmitter, fit(1), 0), 24);
        assert_eq!(usage(Kind::WirelessTransmitter, fit(4), 0), 48);
        assert_eq!(
            usage(Kind::WirelessTransmitter, fit(9), 0),
            48,
            "a fifth range upgrade is not counted, as the range rule caps it"
        );
        assert_eq!(
            usage(
                Kind::WirelessTransmitter,
                Fit {
                    range: 4,
                    creative_range: true,
                    ..Fit::default()
                },
                0
            ),
            16,
            "the creative range upgrade replaces the range fee with its own 0"
        );
    }

    #[test]
    fn a_drive_charges_ten_and_four_for_each_disk() {
        assert_eq!(usage(Kind::DiskDrive, Fit::default(), 0), 10);
        assert_eq!(usage(Kind::DiskDrive, Fit::default(), 1), 14);
        assert_eq!(usage(Kind::DiskDrive, Fit::default(), 9), 46);
    }

    #[test]
    fn a_grid_a_machine_a_cable_and_the_controller_charge_their_upstream_rates() {
        assert_eq!(usage(Kind::Grid, Fit::default(), 0), 10);
        assert_eq!(usage(Kind::Importer, Fit::default(), 0), 2);
        assert_eq!(usage(Kind::Exporter, Fit::default(), 0), 2);
        assert_eq!(usage(Kind::Cable, Fit::default(), 0), 0);
        assert_eq!(usage(Kind::Controller, Fit::default(), 0), 0);
    }

    #[test]
    fn a_machines_upgrades_add_to_its_charge() {
        let four_speed_and_a_stack = Fit {
            speed: 4,
            stack: 1,
            ..Fit::default()
        };
        assert_eq!(
            usage(Kind::Importer, four_speed_and_a_stack, 0),
            34,
            "2 + 4 × 4 + 16"
        );
        assert_eq!(
            usage(
                Kind::Exporter,
                Fit {
                    speed: 1,
                    ..Fit::default()
                },
                0
            ),
            6
        );
        assert_eq!(
            usage(
                Kind::Importer,
                Fit {
                    speed: 9,
                    stack: 4,
                    ..Fit::default()
                },
                0
            ),
            34,
            "a stray stack of upgrades cannot charge past the caps"
        );
    }

    #[test]
    fn a_node_works_only_when_the_network_can_pay_its_charge() {
        assert!(
            Energy::new(16, 16).energized(),
            "exactly its charge is enough"
        );
        assert!(!Energy::new(15, 16).energized());
        assert_eq!(Energy::new(16, 16).draw(), Some(0));
        assert_eq!(Energy::new(15, 16).draw(), None, "no work, nothing taken");
    }

    #[test]
    fn a_tick_takes_exactly_the_charge_and_never_goes_negative() {
        let mut stored = 100;
        let mut ticks = 0;
        while let Some(left) = Energy::new(stored, TRANSMITTER_USAGE).draw() {
            stored = left;
            ticks += 1;
        }
        assert_eq!(ticks, 6, "100 / 16 is 6 whole ticks");
        assert_eq!(stored, 4, "the remainder stays (100 - 96)");
    }

    #[test]
    fn a_networks_energy_is_the_sum_of_its_controllers() {
        assert_eq!(bank([400, 600]), CONTROLLER_CAPACITY);
        assert_eq!(bank([]), 0);
    }

    #[test]
    fn the_energy_type_is_the_four_upstream_levels() {
        assert_eq!(EnergyType::of(1000, 1000), EnergyType::On);
        assert_eq!(EnergyType::of(400, 1000), EnergyType::On, "40 % is on");
        assert_eq!(EnergyType::of(399, 1000), EnergyType::NearlyOn);
        assert_eq!(
            EnergyType::of(300, 1000),
            EnergyType::NearlyOn,
            "30 % is nearly on"
        );
        assert_eq!(EnergyType::of(299, 1000), EnergyType::NearlyOff);
        assert_eq!(
            EnergyType::of(10, 1000),
            EnergyType::NearlyOff,
            "1 % is nearly off"
        );
        assert_eq!(EnergyType::of(9, 1000), EnergyType::Off);
        assert_eq!(EnergyType::of(0, 1000), EnergyType::Off);
        assert_eq!(EnergyType::of(5, 0), EnergyType::Off, "no capacity is off");
    }

    #[test]
    fn the_energy_type_has_the_property_values_the_content_declares() {
        assert_eq!(EnergyType::Off.property(), "off");
        assert_eq!(EnergyType::NearlyOff.property(), "nearly_off");
        assert_eq!(EnergyType::NearlyOn.property(), "nearly_on");
        assert_eq!(EnergyType::On.property(), "on");
    }

    /// A controller's `energy_type` is decided against the state its block
    /// carries now, not against what was last written there: a controller
    /// broken and re-placed at the same position starts at `off`, so its level
    /// must be written even when it equals the old block's.
    #[test]
    fn a_controllers_energy_property_is_written_against_its_current_state() {
        const CAP: u32 = CONTROLLER_CAPACITY;
        assert_eq!(energy_property(Some("off"), 500, CAP), Some("on"));
        assert_eq!(
            energy_property(Some("on"), 500, CAP),
            None,
            "already on: no write"
        );
        assert_eq!(
            energy_property(None, 0, CAP),
            Some("off"),
            "no property yet"
        );
        assert_eq!(energy_property(Some("nearly_on"), 350, CAP), None);
        assert_eq!(energy_property(Some("off"), 350, CAP), Some("nearly_on"));
    }

    #[test]
    fn no_energy_refuses_a_use_before_the_range_is_asked() {
        assert_eq!(
            admit(true, true, Energy::new(0, TRANSMITTER_USAGE), 100.0, 16),
            Err(Refusal::NoEnergy {
                stored: 0,
                usage: TRANSMITTER_USAGE
            }),
            "the node is inactive, so the use is refused for energy, not for range"
        );
        assert_eq!(
            Refusal::NoEnergy {
                stored: 0,
                usage: 16
            }
            .to_string(),
            "not enough energy: 0 of 16 FE"
        );
    }

    #[test]
    fn a_use_with_energy_still_names_the_range() {
        assert_eq!(
            admit(true, true, Energy::new(100, TRANSMITTER_USAGE), 17.0, 16),
            Err(Refusal::OutOfRange {
                distance: 17.0,
                range: 16
            })
        );
        assert_eq!(
            admit(true, true, Energy::new(16, TRANSMITTER_USAGE), 2.5, 16),
            Ok(())
        );
    }

    // --- the wireless grid's own buffer (slice 9) ---------------------------

    #[test]
    fn each_wireless_grid_use_costs_five_fe() {
        assert_eq!(
            charge_item(WIRELESS_GRID_CAPACITY, WirelessUse::Open),
            Ok(995),
            "a full grid pays 5 to open"
        );
        assert_eq!(
            charge_item(WIRELESS_GRID_CAPACITY, WirelessUse::Insert),
            Ok(995),
            "a deposit pays 5"
        );
        assert_eq!(
            charge_item(WIRELESS_GRID_CAPACITY, WirelessUse::Extract),
            Ok(995),
            "a withdrawal pays 5"
        );
    }

    #[test]
    fn the_item_buffer_pays_exactly_and_refuses_below_the_cost() {
        assert_eq!(
            charge_item(5, WirelessUse::Open),
            Ok(0),
            "exactly the cost is enough"
        );
        assert_eq!(
            charge_item(4, WirelessUse::Insert),
            Err(Refusal::NoItemEnergy { stored: 4, cost: 5 })
        );
        assert_eq!(
            charge_item(0, WirelessUse::Extract),
            Err(Refusal::NoItemEnergy { stored: 0, cost: 5 })
        );
    }

    #[test]
    fn the_item_refusal_names_the_items_own_energy_not_the_networks() {
        let item = Refusal::NoItemEnergy {
            stored: 0,
            cost: WIRELESS_GRID_OPEN,
        }
        .to_string();
        let network = Refusal::NoEnergy {
            stored: 0,
            usage: TRANSMITTER_USAGE,
        }
        .to_string();
        assert_eq!(item, "not enough item energy: 0 of 5 FE");
        assert_ne!(
            item, network,
            "an empty grid and an empty network must not read alike"
        );
    }

    #[test]
    fn the_wireless_grids_buffer_is_the_reference_capacity_and_costs() {
        assert_eq!(WIRELESS_GRID_CAPACITY, 1000, "WIRELESS_GRID_CAPACITY");
        assert_eq!(WirelessUse::Open.cost(), 5, "WIRELESS_GRID_OPEN");
        assert_eq!(WirelessUse::Insert.cost(), 5, "WIRELESS_GRID_INSERT");
        assert_eq!(WirelessUse::Extract.cost(), 5, "WIRELESS_GRID_EXTRACT");
    }

    // --- a broken block's own slots on its item (slice 10) ------------------

    #[test]
    fn the_slot_counts_are_what_the_content_registers() {
        assert_eq!(MACHINE_FILTERS, 9, "a machine's filter entries");
        assert_eq!(MACHINE_UPGRADES, 4, "a machine's upgrade slots");
        assert_eq!(TRANSMITTER_SLOTS, 4, "the transmitter's upgrade slots");
        assert_eq!(
            Kind::Importer.own_slots(),
            13,
            "nine filters, four upgrades"
        );
        assert_eq!(
            Kind::Exporter.own_slots(),
            13,
            "nine filters, four upgrades"
        );
        assert_eq!(Kind::WirelessTransmitter.own_slots(), 4, "four upgrades");
        for kind in [Kind::Controller, Kind::Cable, Kind::DiskDrive, Kind::Grid] {
            assert_eq!(kind.own_slots(), 0, "{kind:?} has no container of its own");
        }
    }

    #[test]
    fn a_machines_slots_travel_on_its_item_and_a_drives_do_not() {
        for kind in [Kind::Importer, Kind::Exporter, Kind::WirelessTransmitter] {
            assert!(
                kind.carries_contents(),
                "{kind:?} keeps its own slots on its item"
            );
        }
        for kind in [Kind::Controller, Kind::Cable, Kind::DiskDrive, Kind::Grid] {
            assert!(
                !kind.carries_contents(),
                "{kind:?} does not: a drive's disks spill as items, as upstream drops them"
            );
        }
    }

    #[test]
    fn an_empty_machine_carries_nothing() {
        assert_eq!(carry::<&str>(&[]), None);
        assert_eq!(
            carry::<&str>(&[None, None, None]),
            None,
            "an empty container carries nothing, so the item stays plain"
        );
        assert_eq!(
            carry(&[None, Some("minecraft:dirt")]),
            Some(vec![(1, "minecraft:dirt")]),
            "a slot that held something keeps its index"
        );
        assert_eq!(
            carry(&[Some("refinedstorage:speed_upgrade"), None]),
            Some(vec![(0, "refinedstorage:speed_upgrade")])
        );
    }

    #[test]
    fn a_carried_list_restores_the_slots_it_names() {
        let carried = [
            (0, "refinedstorage:speed_upgrade"),
            (4, "refinedstorage:stack_upgrade"),
            (8, "minecraft:dirt"),
        ];
        assert_eq!(
            restore(&carried, MACHINE_FILTERS + MACHINE_UPGRADES),
            carried.to_vec(),
            "every carried slot is restored where it was"
        );
    }

    #[test]
    fn a_doctored_carried_list_cannot_reach_past_the_container() {
        let carried = [
            (0, "refinedstorage:range_upgrade"),
            (3, "refinedstorage:range_upgrade"),
            (4, "minecraft:diamond"),
            (99, "minecraft:diamond"),
        ];
        assert_eq!(
            restore(&carried, TRANSMITTER_SLOTS),
            vec![
                (0, "refinedstorage:range_upgrade"),
                (3, "refinedstorage:range_upgrade"),
            ],
            "a slot at or past the container is dropped"
        );
        assert_eq!(
            restore(
                &[(2, "minecraft:dirt"), (2, "minecraft:stone")],
                MACHINE_FILTERS
            ),
            vec![(2, "minecraft:dirt")],
            "a slot named twice keeps its first entry"
        );
        assert_eq!(restore::<&str>(&[(0, "x")], 0), vec![], "no slots, nothing");
    }

    #[test]
    fn a_placement_keeps_the_payload_on_the_units_it_did_not_place() {
        assert_eq!(
            placed_hand(false, 2),
            PlacedHand::EngineConsumes,
            "survival takes the placed unit; the second unit keeps its own payload"
        );
        assert_eq!(
            placed_hand(false, 1),
            PlacedHand::EngineConsumes,
            "survival takes the last unit too, and nothing is left to strip"
        );
        assert_eq!(
            placed_hand(true, 1),
            PlacedHand::StripPlaced,
            "creative keeps the stack: the one unit's spent payload comes off"
        );
        assert_eq!(
            placed_hand(true, 2),
            PlacedHand::UnplacedKeep,
            "creative keeps the stack: the unit that was not placed keeps its payload"
        );
        assert_eq!(placed_hand(true, 3), PlacedHand::UnplacedKeep);
    }

    #[test]
    fn one_disk_costs_one_item_from_the_hand_that_held_it() {
        assert_eq!(
            after_taking_one(1),
            None,
            "the last disk leaves an empty hand"
        );
        assert_eq!(after_taking_one(2), Some(1), "a stack of two keeps one");
        assert_eq!(after_taking_one(9), Some(8));
        assert_eq!(
            after_taking_one(0),
            None,
            "nothing held, nothing taken: the insertion must not commit"
        );
    }

    #[test]
    fn a_break_carries_its_slots_only_when_it_hands_over_an_item() {
        assert_eq!(
            break_plan(true),
            BreakPlan::Carry,
            "a break that drops loot carries them on the item"
        );
        assert_eq!(
            break_plan(false),
            BreakPlan::Spill,
            "a break that drops nothing leaves the engine's spill alone"
        );
    }

    #[test]
    fn a_carry_with_no_item_to_ride_falls_back_to_the_ground() {
        assert_eq!(carry_plan(true), CarryPlan::OnTheItem);
        assert_eq!(
            carry_plan(false),
            CarryPlan::BackOnTheGround,
            "no machine item to carry them: they drop, they are not discarded"
        );
    }

    #[test]
    fn only_an_operator_may_write_energy() {
        assert_eq!(ENERGY_LEVEL, 2, "the game master level, as Command::op");
        assert!(!may_write_energy(0), "every player may not charge");
        assert!(!may_write_energy(1), "a moderator may not charge");
        assert!(may_write_energy(2), "a game master may");
        assert!(may_write_energy(4), "an owner may");
    }

    #[test]
    fn only_an_operator_may_mutate_a_network_by_command() {
        assert_eq!(
            MUTATING_COMMAND_LEVEL, ENERGY_LEVEL,
            "the same game master level as the energy writes, as Command::op"
        );
        assert!(
            !may_mutate_network(0),
            "every player may not insert, extract, toggle or filter"
        );
        assert!(!may_mutate_network(1), "a moderator may not");
        assert!(may_mutate_network(2), "a game master may");
        assert!(may_mutate_network(4), "an owner may");
    }

    // --- slice 14: the external storage ------------------------------------

    #[test]
    fn an_external_storage_exposes_what_it_faces() {
        let external = External::of([TestItem::new("minecraft:stone", 8)]);
        assert_eq!(
            external.disk().total(),
            8,
            "the chest's stock is on the network"
        );
        assert_eq!(external.resources(), 1, "one resource in the faced chest");
        let disks = [external.disk().clone()];
        assert_eq!(view(&disks, "", GRID_SLOTS, |_| 64).len(), 1);
    }

    #[test]
    fn an_external_storage_facing_air_contributes_nothing() {
        let external = External::<TestItem>::of([]);
        assert_eq!(external.disk().total(), 0, "nothing faced, nothing exposed");
        assert_eq!(external.resources(), 0);
        let disks = [external.disk().clone()];
        assert!(view(&disks, "", GRID_SLOTS, |_| 64).is_empty());
    }

    #[test]
    fn an_external_storage_merges_slots_of_one_resource() {
        let external = External::of([
            TestItem::new("minecraft:stone", 3),
            TestItem::new("minecraft:stone", 5),
        ]);
        assert_eq!(
            external.resources(),
            1,
            "two slots of stone are one resource"
        );
        assert_eq!(external.disk().total(), 8);
    }

    #[test]
    fn an_external_storage_has_no_capacity_ceiling() {
        let mut disk = Disk::unlimited();
        assert_eq!(disk.free(), u64::MAX);
        assert_eq!(
            disk.insert(TestItem::new("minecraft:dirt", 100_000)),
            100_000
        );
        assert_eq!(disk.total(), 100_000, "an external storage never refuses");
    }

    #[test]
    fn an_external_storage_charges_six_fe_per_tick() {
        assert_eq!(
            EXTERNAL_STORAGE_USAGE, 6,
            "DefaultEnergyUsage.EXTERNAL_STORAGE"
        );
        assert_eq!(usage(Kind::ExternalStorage, Fit::default(), 0), 6);
    }

    // --- slice 15: the interface -------------------------------------------

    const DIAMOND: &str = "minecraft:diamond";

    #[test]
    fn an_interface_exports_a_requested_resource_from_the_network() {
        assert_eq!(
            interface_plan(Some(DIAMOND), None, 5, INTERFACE_EXPORT_LIMIT),
            InterfaceStep::Extract {
                key: DIAMOND.to_owned(),
                amount: 5,
            },
            "the five diamonds on the disk fill the empty buffer slot"
        );
    }

    #[test]
    fn an_interface_export_is_capped_by_the_transfer_quota() {
        assert_eq!(
            interface_plan(Some(DIAMOND), None, 100, INTERFACE_EXPORT_LIMIT),
            InterfaceStep::Extract {
                key: DIAMOND.to_owned(),
                amount: 64,
            },
            "ItemResourceType.getInterfaceExportLimit() is 64 for items"
        );
    }

    #[test]
    fn an_interface_refills_only_what_the_hopper_drained() {
        assert_eq!(
            interface_plan(Some(DIAMOND), Some((DIAMOND, 3)), 2, INTERFACE_EXPORT_LIMIT),
            InterfaceStep::Extract {
                key: DIAMOND.to_owned(),
                amount: 2,
            },
            "three of the five are already in the buffer, so the network holds two"
        );
    }

    #[test]
    fn an_interface_with_no_filter_exports_nothing() {
        assert_eq!(
            interface_plan(None, None, 5, INTERFACE_EXPORT_LIMIT),
            InterfaceStep::Nothing,
            "an unconfigured slot has no resource to export"
        );
    }

    #[test]
    fn an_interface_returns_a_resource_the_filter_no_longer_wants() {
        assert_eq!(
            interface_plan(None, Some((DIAMOND, 5)), 0, INTERFACE_EXPORT_LIMIT),
            InterfaceStep::Return {
                key: DIAMOND.to_owned(),
                amount: 5,
            },
            "what an external block put in an unconfigured slot goes back to the network"
        );
    }

    #[test]
    fn an_interface_returns_a_replaced_resource() {
        assert_eq!(
            interface_plan(
                Some("minecraft:stone"),
                Some((DIAMOND, 5)),
                8,
                INTERFACE_EXPORT_LIMIT
            ),
            InterfaceStep::Return {
                key: DIAMOND.to_owned(),
                amount: 5,
            },
            "a filter change returns the old resource before exporting the new one"
        );
    }

    #[test]
    fn an_interface_charges_four_fe_per_tick() {
        assert_eq!(
            INTERFACE_USAGE, 4,
            "DefaultEnergyUsage.INTERFACE (not EXTERNAL_STORAGE's 6)"
        );
        assert_eq!(usage(Kind::Interface, Fit::default(), 0), 4);
    }

    #[test]
    fn an_interface_exposes_nine_slots_in_each_row() {
        assert_eq!(INTERFACE_SLOTS, 9, "InterfaceBlockEntity.EXPORT_SLOTS");
        assert_eq!(
            Kind::Interface.own_slots(),
            18,
            "nine filter entries plus nine buffer slots"
        );
        assert_eq!(Kind::Interface.block_id(), "refinedstorage:interface");
        assert_eq!(
            Kind::from_block("refinedstorage:interface"),
            Some(Kind::Interface)
        );
    }

    // --- slice 17: the storage block ---------------------------------------

    #[test]
    fn a_storage_block_tier_names_its_own_capacity() {
        for (block, capacity) in [
            ("refinedstorage:1k_storage_block", CAPACITY_1K),
            ("refinedstorage:4k_storage_block", CAPACITY_4K),
            ("refinedstorage:16k_storage_block", CAPACITY_16K),
            ("refinedstorage:64k_storage_block", CAPACITY_64K),
        ] {
            assert_eq!(
                storage_block_capacity(block),
                Some(capacity),
                "ItemStorageVariant's capacity for {block}"
            );
        }
        assert_eq!(storage_block_capacity("refinedstorage:grid"), None);
        assert_eq!(storage_block_capacity("minecraft:chest"), None);
    }

    #[test]
    fn a_storage_block_is_charged_by_its_tier() {
        assert_eq!(
            STORAGE_BLOCK_USAGE,
            [2, 4, 6, 8, 16],
            "DefaultEnergyUsage ONE_K/FourK/SIXTEEN_K/SIXTY_FOUR_K/CREATIVE_STORAGE_BLOCK"
        );
        for (tier, fe) in [0, 1, 2, 3].into_iter().zip([2, 4, 6, 8]) {
            assert_eq!(storage_block_usage(tier), fe, "tier {tier}");
            assert_eq!(
                usage(
                    Kind::StorageBlock,
                    Fit {
                        storage_tier: tier,
                        ..Fit::default()
                    },
                    0
                ),
                fe,
                "the tick charges the tier, not a flat rate"
            );
        }
        assert_eq!(
            Kind::from_block("refinedstorage:16k_storage_block"),
            Some(Kind::StorageBlock),
            "every tier is a network node of one kind"
        );
    }

    #[test]
    fn a_storage_blocks_disk_cannot_hold_more_than_the_block() {
        for (block, capacity) in [
            ("refinedstorage:1k_storage_block", CAPACITY_1K),
            ("refinedstorage:4k_storage_block", CAPACITY_4K),
        ] {
            let room = storage_block_capacity(block).expect("a storage block has a capacity");
            let room_u32 = u32::try_from(room).expect("a storage capacity fits in u32");
            let mut disk = Disk::new(room);
            assert_eq!(
                disk.insert(TestItem::new("minecraft:diamond", 1500)),
                1500.min(room_u32),
                "{block} takes no more than its capacity"
            );
            for _ in 0..3 {
                assert_eq!(
                    disk.insert(TestItem::new("minecraft:diamond", 1)),
                    u32::from(room > 1500),
                    "{block} must stop at its own capacity"
                );
            }
            assert_eq!(disk.total(), capacity.min(1503));
        }
    }

    // --- slice 18: the creative storage block -------------------------------

    /// The disk the block entity would build for a storage-block id.
    fn block_disk(block: &str) -> Disk<TestItem> {
        match storage_block_disk_capacity(block) {
            Some(DiskCapacity::Unlimited) => Disk::unlimited(),
            Some(DiskCapacity::Items(room)) => Disk::new(room),
            None => Disk::new(0),
        }
    }

    #[test]
    fn the_creative_storage_block_has_no_capacity_ceiling() {
        assert_eq!(
            storage_block_disk_capacity(CREATIVE_STORAGE_BLOCK),
            Some(DiskCapacity::Unlimited),
            "upstream ItemStorageVariant.CREATIVE has a null capacity"
        );
        assert_eq!(
            storage_block_disk_capacity("refinedstorage:64k_storage_block"),
            Some(DiskCapacity::Items(CAPACITY_64K)),
            "the finite tiers are unchanged"
        );
    }

    #[test]
    fn the_creative_storage_block_charges_sixteen_fe_per_tick() {
        assert_eq!(
            storage_block_usage(4),
            16,
            "DefaultEnergyUsage.CREATIVE_STORAGE_BLOCK"
        );
        assert_eq!(
            usage(
                Kind::StorageBlock,
                Fit {
                    storage_tier: 4,
                    ..Fit::default()
                },
                0
            ),
            16,
            "the tick charges the creative tier, not the 64k rate"
        );
    }

    #[test]
    fn a_creative_storage_block_takes_100000_diamonds_while_a_64k_clips() {
        let mut creative = block_disk(CREATIVE_STORAGE_BLOCK);
        assert_eq!(
            creative.insert(TestItem::new("minecraft:diamond", 100_000)),
            100_000,
            "the creative block has no ceiling"
        );
        assert_eq!(creative.total(), 100_000);

        let mut finite = block_disk("refinedstorage:64k_storage_block");
        assert_eq!(
            finite.insert(TestItem::new("minecraft:diamond", 100_000)),
            CAPACITY_64K as u32,
            "the 64k block clips at its own capacity"
        );
        assert_eq!(finite.total(), CAPACITY_64K);
    }

    #[test]
    fn the_creative_storage_block_is_a_network_node() {
        assert_eq!(
            Kind::from_block(CREATIVE_STORAGE_BLOCK),
            Some(Kind::StorageBlock),
            "the creative tier joins the network like the four finite ones"
        );
    }

    // Slice 19 (detector) — RED. Upstream `DetectorNetworkNode.isActivated`
    // compares the network amount of the configured resource with a threshold.
    #[test]
    fn detector_modes_compare_the_network_amount_to_the_threshold() {
        // EQUAL holds only at the exact amount.
        assert!(
            detector_activated(DetectorMode::Equal, 5, 5),
            "EQUAL at 5 of 5"
        );
        assert!(
            !detector_activated(DetectorMode::Equal, 4, 5),
            "EQUAL below"
        );
        assert!(
            !detector_activated(DetectorMode::Equal, 6, 5),
            "EQUAL above"
        );
        // ABOVE holds strictly greater than the set value.
        assert!(
            detector_activated(DetectorMode::Above, 6, 5),
            "ABOVE at 6 of 5"
        );
        assert!(
            !detector_activated(DetectorMode::Above, 5, 5),
            "ABOVE not at equal"
        );
        // UNDER holds strictly less than the set value.
        assert!(
            detector_activated(DetectorMode::Under, 4, 5),
            "UNDER at 4 of 5"
        );
        assert!(
            !detector_activated(DetectorMode::Under, 5, 5),
            "UNDER not at equal"
        );
    }

    // Slice 40: the amount strategy upstream swaps on FUZZY_MODE.
    #[test]
    fn detector_amount_matches_the_exact_resource_unless_fuzzy() {
        let plain_sword = "minecraft:diamond_sword#0#";
        assert_eq!(
            detector_amount([("minecraft:diamond_sword#5#", 1)], plain_sword, false),
            0,
            "exact mode: the plain sword is not the damage-5 one (DetectorAmountStrategyImpl)"
        );
        assert_eq!(
            detector_amount([("minecraft:diamond_sword#5#", 1)], plain_sword, true),
            1,
            "fuzzy mode sums the item id (FuzzyDetectorAmountStrategy)"
        );
        assert_eq!(
            detector_amount([("minecraft:diamond#0#", 5)], "minecraft:diamond#0#", false),
            5,
            "the exact key still matches itself"
        );
        assert_eq!(
            detector_amount([("minecraft:diamond#0#", 5)], "minecraft:diamond", false),
            5,
            "a bare configured id names the default resource"
        );
    }

    #[test]
    fn detector_signal_is_fifteen_only_when_activated() {
        assert_eq!(
            detector_signal(true),
            15,
            "DetectorBlock.getSignal when POWERED"
        );
        assert_eq!(
            detector_signal(false),
            0,
            "DetectorBlock.getSignal when not POWERED"
        );
    }

    #[test]
    fn a_detector_is_a_signal_source_and_answers_fifteen_while_powered() {
        let on = detector_redstone(true);
        assert!(
            on.signal_source,
            "DetectorBlock.isSignalSource is always true"
        );
        assert_eq!(on.weak_signal, 15, "DetectorBlock.getSignal when POWERED");
        assert_eq!(on.analog_output, 15, "a comparator reads the same 15");
        assert_eq!(on.strong_signal, 0, "getDirectSignal is not overridden");
        let off = detector_redstone(false);
        assert!(
            off.signal_source,
            "still a source unpowered: dust still connects"
        );
        assert_eq!(
            off.weak_signal, 0,
            "DetectorBlock.getSignal when not POWERED"
        );
        assert_eq!(off.analog_output, 0);
        assert_eq!(off.strong_signal, 0);
    }

    #[test]
    fn detector_energy_is_two_fe_per_tick() {
        assert_eq!(DETECTOR_USAGE, 2, "DefaultEnergyUsage.DETECTOR");
        assert_eq!(
            usage(Kind::Detector, Fit::default(), 0),
            2,
            "the detector's own node charge"
        );
    }

    #[test]
    fn the_detector_is_a_network_node() {
        assert_eq!(
            Kind::from_block(DETECTOR_ID),
            Some(Kind::Detector),
            "the detector joins the network like the other machine nodes"
        );
    }

    // --- slice 39: the detector's menu (red first) --------------------------

    #[test]
    fn the_detector_mode_button_cycles_under_equal_above() {
        assert_eq!(
            cycle_detector_mode(DetectorMode::Under),
            DetectorMode::Equal,
            "DetectorModeSideButtonWidget.toggle: UNDER -> EQUAL"
        );
        assert_eq!(
            cycle_detector_mode(DetectorMode::Equal),
            DetectorMode::Above,
            "EQUAL -> ABOVE"
        );
        assert_eq!(
            cycle_detector_mode(DetectorMode::Above),
            DetectorMode::Under,
            "ABOVE -> UNDER"
        );
        assert_eq!(
            apply_detector_press(DetectorPress::Mode, DetectorMode::Under, 4),
            (DetectorMode::Equal, 4),
            "the mode press leaves the amount alone"
        );
    }

    #[test]
    fn a_detector_amount_button_moves_by_its_increment_and_stops_at_zero() {
        assert_eq!(detector_press(2), DetectorPress::Amount(10));
        assert_eq!(
            apply_detector_press(DetectorPress::Amount(10), DetectorMode::Equal, 4),
            (DetectorMode::Equal, 14),
            "the +10 increment"
        );
        assert_eq!(
            apply_detector_press(detector_press(5), DetectorMode::Equal, 4).1,
            0,
            "-10 from 4 stops at 0: a detector amount is never negative"
        );
        assert_eq!(
            apply_detector_press(detector_press(3), DetectorMode::Equal, 4).1,
            68,
            "the +64 increment"
        );
    }

    #[test]
    fn a_committed_amount_button_carries_the_typed_value() {
        assert_eq!(
            detector_press(DETECTOR_AMOUNT_COMMIT + 4),
            DetectorPress::Commit(4),
            "the field's value travels in the button id"
        );
        assert_eq!(
            apply_detector_press(DetectorPress::Commit(4), DetectorMode::Above, 0),
            (DetectorMode::Above, 4),
            "a commit writes the typed amount and keeps the mode"
        );
        assert_eq!(detector_press(DETECTOR_MODE_BUTTON), DetectorPress::Mode);
        assert_eq!(detector_press(DETECTOR_FOCUS_BUTTON), DetectorPress::Focus);
        assert_eq!(
            detector_press(DETECTOR_FUZZY_BUTTON),
            DetectorPress::Fuzzy,
            "the fuzzy button is its own press"
        );
        assert_eq!(detector_press(999), DetectorPress::Unknown);
    }

    #[test]
    fn the_fuzzy_button_toggles_the_fuzzy_flag_alone() {
        assert!(
            apply_detector_fuzzy(DetectorPress::Fuzzy, false),
            "a press turns fuzzy mode on"
        );
        assert!(
            !apply_detector_fuzzy(DetectorPress::Fuzzy, true),
            "the next press turns it off"
        );
        assert!(
            !apply_detector_fuzzy(DetectorPress::Mode, false),
            "another control leaves it alone"
        );
        assert_eq!(
            apply_detector_press(DetectorPress::Fuzzy, DetectorMode::Above, 4),
            (DetectorMode::Above, 4),
            "the fuzzy press carries no mode or amount"
        );
    }

    #[test]
    fn the_detector_menu_data_round_trips_its_mode_amount_and_fuzzy() {
        assert_eq!(
            detector_menu_data(DetectorMode::Above, 65_537, true),
            [2, 1, 1, 1],
            "the mode's index, the amount in two 16-bit halves and the fuzzy flag"
        );
        assert_eq!(
            detector_menu_data(DetectorMode::Under, 0, false),
            [0, 0, 0, 0]
        );
        assert_eq!(detector_data_mode(&[0, 0, 0]), DetectorMode::Under);
        assert_eq!(detector_data_mode(&[2, 0, 0]), DetectorMode::Above);
        assert_eq!(
            detector_data_mode(&[]),
            DetectorMode::Equal,
            "an empty data slot list is upstream's default"
        );
        assert_eq!(detector_data_amount(&[2, 1, 1]), 65_537);
        assert_eq!(detector_data_amount(&[]), 0);
        assert!(detector_data_fuzzy(&[2, 1, 1, 1]));
        assert!(!detector_data_fuzzy(&[2, 1, 1, 0]));
        assert!(
            !detector_data_fuzzy(&[]),
            "an absent fuzzy slot reads off, upstream's default"
        );
    }

    #[test]
    fn the_detector_mode_names_round_trip() {
        for mode in [
            DetectorMode::Under,
            DetectorMode::Equal,
            DetectorMode::Above,
        ] {
            assert_eq!(detector_mode(detector_mode_name(mode)), mode, "{mode:?}");
        }
        assert_eq!(detector_mode("above"), DetectorMode::Above);
        assert_eq!(
            detector_mode("nonsense"),
            DetectorMode::Equal,
            "an unknown saved name is the default"
        );
    }

    #[test]
    fn the_detector_controls_hit_their_drawn_rects() {
        for control in [
            DetectorControl::Mode,
            DetectorControl::Field,
            DetectorControl::Set,
            DetectorControl::Fuzzy,
            DetectorControl::Increment(64),
            DetectorControl::Increment(-10),
        ] {
            let centre = detector_control_center(control).expect("a drawn control has a centre");
            assert_eq!(detector_control_at(centre), Some(control), "{control:?}");
        }
        assert_eq!(
            detector_control_at([0.0, 0.0]),
            None,
            "the panel's corner is not a control"
        );
        assert!(in_rect([10.0, 20.0], [8.0, 16.0, 70.0, 16.0]));
        assert!(
            !in_rect([78.0, 20.0], [8.0, 16.0, 70.0, 16.0]),
            "the right edge is out"
        );
    }

    #[test]
    fn the_amount_field_takes_digits_and_backspace() {
        let mut text = String::new();
        assert!(detector_field_type(&mut text, '4'));
        assert!(detector_field_type(&mut text, '2'));
        assert_eq!(text, "42");
        assert!(!detector_field_type(&mut text, 'x'), "only digits");
        detector_field_backspace(&mut text);
        assert_eq!(text, "4");
        assert_eq!(detector_field_value(&text), Some(4));
        assert_eq!(
            detector_field_value(""),
            None,
            "an empty field has no value"
        );
    }

    // --- slice 20: storage monitor (red first) ------------------------------

    #[test]
    fn a_monitor_sums_every_disk_entry_of_its_configured_resource() {
        let entries = [
            ("minecraft:diamond", 5u32),
            ("minecraft:gold_ingot", 9),
            ("minecraft:diamond#1#{}", 3),
        ];
        assert_eq!(
            monitor_amount(entries, Some("minecraft:diamond")),
            8,
            "the same id, whatever its damage/components, is one resource"
        );
    }

    #[test]
    fn an_unconfigured_monitor_reports_zero() {
        let entries = [("minecraft:diamond", 5u32)];
        assert_eq!(
            monitor_amount(entries, None),
            0,
            "no configured resource displays nothing"
        );
    }

    #[test]
    fn a_monitor_insert_takes_only_the_configured_resource() {
        assert_eq!(
            monitor_insert(Some("minecraft:diamond"), "minecraft:diamond", 7),
            Some(7),
            "the whole held stack of the configured resource is offered"
        );
        assert_eq!(
            monitor_insert(Some("minecraft:diamond"), "minecraft:gold_ingot", 7),
            None,
            "ItemStorageMonitorInsertionStrategy refuses a different resource"
        );
        assert_eq!(
            monitor_insert(None, "minecraft:diamond", 7),
            None,
            "an unconfigured monitor refuses every insert"
        );
    }

    #[test]
    fn a_monitor_extract_takes_a_full_stack_or_one() {
        assert_eq!(
            monitor_extract(Some("minecraft:diamond"), "minecraft:diamond", 70, true),
            Some(STORAGE_MONITOR_STACK),
            "a normal front-face click takes a full stack"
        );
        assert_eq!(
            monitor_extract(Some("minecraft:diamond"), "minecraft:diamond", 70, false),
            Some(1),
            "a sneaking front-face click takes one"
        );
        assert_eq!(
            monitor_extract(Some("minecraft:diamond"), "minecraft:diamond", 5, true),
            Some(5),
            "a short network gives what it has, not a full stack"
        );
    }

    #[test]
    fn a_monitor_extract_refuses_a_different_or_empty_resource() {
        assert_eq!(
            monitor_extract(Some("minecraft:diamond"), "minecraft:gold_ingot", 70, true),
            None,
            "extraction is only of the configured resource"
        );
        assert_eq!(
            monitor_extract(Some("minecraft:diamond"), "minecraft:diamond", 0, false),
            None,
            "an empty network extracts nothing"
        );
    }

    #[test]
    fn a_monitor_charges_four_fe_per_tick_and_is_a_network_node() {
        assert_eq!(
            STORAGE_MONITOR_USAGE, 4,
            "DefaultEnergyUsage.STORAGE_MONITOR"
        );
        assert_eq!(
            usage(Kind::StorageMonitor, Fit::default(), 0),
            4,
            "the monitor's own node charge"
        );
        assert_eq!(
            Kind::from_block(STORAGE_MONITOR_ID),
            Some(Kind::StorageMonitor),
            "the monitor joins the network like the other machine nodes"
        );
    }

    // --- slice 21: the command's action/argument parser (red first) -----------

    #[test]
    fn a_monitor_command_without_an_action_asks_for_the_readout() {
        assert_eq!(
            parse_monitor_action("", ""),
            Some(MonitorAction::Readout),
            "the bare invocation prints the monitor's line"
        );
    }

    #[test]
    fn an_insert_command_parses_its_count_from_the_second_word() {
        assert_eq!(
            parse_monitor_action("insert", "5"),
            Some(MonitorAction::Insert { count: 5 }),
            "the two word arguments reach the same insert rule the clicks use"
        );
    }

    #[test]
    fn an_extract_command_parses_the_one_word() {
        assert_eq!(
            parse_monitor_action("extract", "one"),
            Some(MonitorAction::Extract { one: true }),
            "a sneaking click takes one item"
        );
        assert_eq!(
            parse_monitor_action("extract", ""),
            Some(MonitorAction::Extract { one: false }),
            "a plain click takes a full stack"
        );
    }

    #[test]
    fn an_unknown_monitor_action_or_a_non_numeric_count_is_refused() {
        assert_eq!(
            parse_monitor_action("frobnicate", "5"),
            None,
            "an unknown action is not silently a readout"
        );
        assert_eq!(
            parse_monitor_action("insert", "many"),
            None,
            "a non-numeric count cannot become zero items"
        );
    }

    #[test]
    fn a_monitor_insert_matches_the_id_part_of_a_held_resource_key() {
        assert_eq!(
            monitor_insert(Some("minecraft:diamond"), "minecraft:diamond#0#{}", 7),
            Some(7),
            "a held stack's resource key carries damage and components after the id"
        );
    }

    // --- the portable grid (slice 26) ---------------------------------------

    #[test]
    fn the_portable_grids_buffer_is_the_reference_capacity_and_costs() {
        assert_eq!(PORTABLE_GRID_CAPACITY, 1000, "PORTABLE_GRID_CAPACITY");
        assert_eq!(PORTABLE_GRID_OPEN, 5, "PORTABLE_GRID_OPEN");
        assert_eq!(PORTABLE_GRID_INSERT, 5, "PORTABLE_GRID_INSERT");
        assert_eq!(PORTABLE_GRID_EXTRACT, 5, "PORTABLE_GRID_EXTRACT");
        assert_eq!(PortableUse::Open.cost(), PORTABLE_GRID_OPEN);
        assert_eq!(PortableUse::Insert.cost(), PORTABLE_GRID_INSERT);
        assert_eq!(PortableUse::Extract.cost(), PORTABLE_GRID_EXTRACT);
    }

    #[test]
    fn the_disk_slot_costs_one_view_entry() {
        assert_eq!(PORTABLE_VIEW_SLOTS, GRID_SLOTS - 1);
        assert_eq!(PORTABLE_VIEW_SLOTS, 53, "one 9x6 row is the disk slot");
    }

    #[test]
    fn a_portable_grid_pays_five_fe_for_each_use() {
        assert_eq!(
            charge_portable_item(PORTABLE_GRID_CAPACITY, PortableUse::Open),
            Ok(995),
            "a full item buffer pays 5 to open"
        );
        assert_eq!(
            charge_portable_block(PORTABLE_GRID_CAPACITY, PortableUse::Insert),
            Ok(995),
            "a full block buffer pays 5 for a deposit"
        );
        assert_eq!(
            charge_portable_block(PORTABLE_GRID_CAPACITY, PortableUse::Extract),
            Ok(995),
            "a full block buffer pays 5 for a withdrawal"
        );
    }

    #[test]
    fn a_portable_buffer_pays_exactly_and_refuses_below_the_cost() {
        assert_eq!(
            charge_portable_item(5, PortableUse::Open),
            Ok(0),
            "exactly the cost is enough"
        );
        assert_eq!(
            charge_portable_item(4, PortableUse::Insert),
            Err(Refusal::NoItemEnergy { stored: 4, cost: 5 }),
            "the item's shortfall names the item's energy"
        );
        assert_eq!(
            charge_portable_block(4, PortableUse::Extract),
            Err(Refusal::NoEnergy {
                stored: 4,
                usage: 5
            }),
            "the block's shortfall names the block's energy"
        );
    }

    #[test]
    fn a_portable_grid_is_active_only_with_a_disk_and_energy() {
        assert!(!portable_active(false, 1000), "no disk, no storage");
        assert!(!portable_active(true, 0), "no energy, nothing works");
        assert!(portable_active(true, 1), "a disk and one FE is enough");
    }

    #[test]
    fn the_disk_slot_takes_one_storage_disk() {
        use DiskSlotPlan::{Nothing, Put, Refuse, Take};
        use Held::{Disk, Empty, Other};
        assert_eq!(
            disk_slot_plan(false, Disk, false),
            Put,
            "an empty slot takes a disk"
        );
        assert_eq!(
            disk_slot_plan(false, Disk, true),
            Put,
            "a quick-moved disk lands too"
        );
        assert_eq!(
            disk_slot_plan(false, Other, false),
            Nothing,
            "a stick is not a disk"
        );
        assert_eq!(disk_slot_plan(false, Empty, false), Nothing);
        assert_eq!(
            disk_slot_plan(true, Empty, false),
            Take,
            "an empty hand takes the disk"
        );
        assert_eq!(
            disk_slot_plan(true, Empty, true),
            Take,
            "a quick-move takes it"
        );
        assert_eq!(
            disk_slot_plan(true, Disk, true),
            Take,
            "quick-move beats the swap"
        );
        assert_eq!(
            disk_slot_plan(true, Disk, false),
            Refuse,
            "no swap of two disks"
        );
        assert_eq!(
            disk_slot_plan(true, Other, false),
            Refuse,
            "a stick cannot replace it"
        );
    }

    #[test]
    fn only_a_storage_disk_is_a_disk() {
        assert!(is_storage_disk("refinedstorage:1k_storage_disk"));
        assert!(is_storage_disk("refinedstorage:64k_storage_disk"));
        assert!(is_storage_disk("refinedstorage:creative_storage_disk"));
        assert!(!is_storage_disk("refinedstorage:storage_housing"));
        assert!(!is_storage_disk("minecraft:stick"));
    }

    #[test]
    fn the_crafting_grid_menu_counts_are_upstreams() {
        assert_eq!(CRAFTING_GRID_USAGE, 14, "DefaultEnergyUsage.CRAFTING_GRID");
        assert_eq!(
            usage(Kind::CraftingGrid, Fit::default(), 0),
            CRAFTING_GRID_USAGE,
            "the crafting grid is an always-on node charged per tick"
        );
        assert_eq!(CRAFTING_MATRIX, 9, "a 3x3 matrix");
        assert_eq!(CRAFTING_RESULT, 9, "the result follows the matrix");
        assert_eq!(CRAFTING_VIEW_SLOTS, 44, "the 9x6 menu minus ten slots");
        assert_eq!(crafting_view_slot(0), 10);
        assert_eq!(crafting_view_slot(CRAFTING_VIEW_SLOTS - 1), 53);
    }

    #[test]
    fn the_crafting_slots_are_matrix_result_then_view() {
        use CraftSlot::{Matrix, Outside, Result, View};
        assert_eq!(craft_slot(0), Matrix(0));
        assert_eq!(craft_slot(8), Matrix(8));
        assert_eq!(craft_slot(9), Result);
        assert_eq!(craft_slot(10), View(0));
        assert_eq!(craft_slot(53), View(43));
        assert_eq!(craft_slot(54), Outside);
    }

    #[test]
    fn a_craft_takes_the_network_only_for_a_single_item_it_holds() {
        assert_eq!(
            craft_take(1, true),
            CraftTake::Network,
            "one item the network holds: the network pays and the cell stays a template"
        );
        assert_eq!(
            craft_take(1, false),
            CraftTake::Matrix,
            "the network lacks it: the cell pays"
        );
        assert_eq!(
            craft_take(2, true),
            CraftTake::Matrix,
            "a stack of two pays from the cell first"
        );
    }

    #[test]
    fn the_result_goes_to_an_empty_or_matching_cursor_and_elsewhere_on_a_quick_move() {
        let output = ("refinedstorage:processor_binding", 8);
        assert_eq!(result_take(None, output, 64, false), ResultTake::Cursor);
        assert_eq!(
            result_take(Some(output), output, 64, false),
            ResultTake::Cursor,
            "a cursor already holding the result takes more"
        );
        assert_eq!(
            result_take(Some(("minecraft:diamond", 1)), output, 64, false),
            ResultTake::Refuse,
            "another resource on the cursor: nothing is taken"
        );
        assert_eq!(
            result_take(
                Some(("refinedstorage:processor_binding", 60)),
                output,
                64,
                false
            ),
            ResultTake::Refuse,
            "no room on the cursor"
        );
        assert_eq!(
            result_take(Some(("minecraft:diamond", 1)), output, 64, true),
            ResultTake::Inventory,
            "a quick move skips the cursor"
        );
    }

    #[test]
    fn a_remainder_takes_the_cell_it_emptied_or_merges_or_goes_to_the_player() {
        assert_eq!(
            remainder_route(None, "minecraft:bucket"),
            RemainderRoute::Slot,
            "the emptied cell takes the remainder"
        );
        assert_eq!(
            remainder_route(Some("minecraft:milk_bucket"), "minecraft:milk_bucket"),
            RemainderRoute::Merge,
            "the same resource merges into the cell"
        );
        assert_eq!(
            remainder_route(Some("minecraft:stick"), "minecraft:bucket"),
            RemainderRoute::Inventory,
            "another resource goes to the player"
        );
    }

    // --- the pattern grid (slice 28) ---

    /// A matrix of `cells`: `(index, id, count)` at each named index.
    fn matrix(cells: &[(usize, &str, u32)]) -> Vec<Option<PatternCell>> {
        let mut matrix: Vec<Option<PatternCell>> = (0..PATTERN_MATRIX).map(|_| None).collect();
        for (cell, id, count) in cells {
            matrix[*cell] = Some(PatternCell::new(*id, *count));
        }
        matrix
    }

    #[test]
    fn the_pattern_grid_menu_counts_are_upstreams() {
        assert_eq!(PATTERN_GRID_USAGE, 14, "DefaultEnergyUsage.PATTERN_GRID");
        assert_eq!(
            usage(Kind::PatternGrid, Fit::default(), 0),
            PATTERN_GRID_USAGE,
            "the pattern grid is an always-on node charged per tick"
        );
        assert_eq!(PATTERN_MATRIX, 9, "a 3x3 matrix");
        assert_eq!(PATTERN_RESULT, 9, "the result follows the matrix");
        assert_eq!(PATTERN_INPUT, 10, "the pattern input follows the result");
        assert_eq!(PATTERN_OUTPUT, 11, "the pattern output follows the input");
        assert_eq!(PATTERN_VIEW_SLOTS, 42, "the 9x6 menu minus twelve slots");
        assert_eq!(pattern_view_slot(0), 12);
        assert_eq!(pattern_view_slot(PATTERN_VIEW_SLOTS - 1), 53);
    }

    #[test]
    fn the_pattern_slots_are_matrix_result_input_output_then_view() {
        use PatternSlot::{Input, Matrix, Output, Outside, Result, View};
        assert_eq!(pattern_slot(0), Matrix(0));
        assert_eq!(pattern_slot(8), Matrix(8));
        assert_eq!(pattern_slot(9), Result);
        assert_eq!(pattern_slot(10), Input);
        assert_eq!(pattern_slot(11), Output);
        assert_eq!(pattern_slot(12), View(0));
        assert_eq!(pattern_slot(53), View(41));
        assert_eq!(pattern_slot(54), Outside);
    }

    #[test]
    fn an_encoded_pattern_keeps_its_filled_cells_and_its_output() {
        let encoded = EncodedPattern::encode(
            &matrix(&[
                (0, "minecraft:string", 1),
                (4, "minecraft:slime_ball", 1),
                (8, "minecraft:string", 1),
            ]),
            PatternCell::new("refinedstorage:processor_binding", 8),
        )
        .expect("a matrix with items encodes");
        assert_eq!(encoded.input().len(), 3, "only filled cells are kept");
        assert_eq!(encoded.input()[0].cell, 0);
        assert_eq!(encoded.input()[1].cell, 4);
        assert_eq!(encoded.input()[2].cell, 8);
        assert_eq!(
            encoded.output(),
            Some(&PatternCell::new("refinedstorage:processor_binding", 8))
        );
        let decoded = encoded.decode_input();
        assert_eq!(decoded.len(), PATTERN_MATRIX);
        assert_eq!(decoded[0], Some(PatternCell::new("minecraft:string", 1)));
        assert_eq!(
            decoded[4],
            Some(PatternCell::new("minecraft:slime_ball", 1))
        );
        assert_eq!(decoded[1], None);
        assert_eq!(
            EncodedPattern::encode(&matrix(&[]), PatternCell::new("minecraft:stick", 1)),
            None,
            "an empty matrix encodes nothing"
        );
    }

    #[test]
    fn a_pattern_state_text_round_trips() {
        let encoded = EncodedPattern::encode(
            &matrix(&[
                (0, "minecraft:string", 1),
                (4, "minecraft:slime_ball", 1),
                (8, "minecraft:string", 1),
            ]),
            PatternCell::new("refinedstorage:processor_binding", 8),
        )
        .expect("a matrix with items encodes");
        let state = encoded.to_state();
        assert_eq!(
            EncodedPattern::from_state(&state),
            Some(encoded.clone()),
            "the state round-trips"
        );
        assert_eq!(
            encoded.summary(),
            "minecraft:string x1, minecraft:slime_ball x1, minecraft:string x1 -> refinedstorage:processor_binding x8"
        );
        for bad in [
            "",
            "crafting|",
            "crafting|9=minecraft:string:1|minecraft:stick:1",
            "crafting|0=minecraft:string:0|minecraft:stick:1",
            "crafting|0=minecraft:string:1;0=minecraft:string:1|minecraft:stick:1",
            "crafting|0=minecraft:string:1",
            "processing|0=minecraft:string:1|minecraft:stick:1",
        ] {
            assert_eq!(EncodedPattern::from_state(bad), None, "malformed {bad:?}");
        }
    }

    #[test]
    fn a_pattern_input_decodes_or_encodes_but_only_when_the_matrix_matches() {
        assert_eq!(
            pattern_action(PatternHeld::Encoded, false, true),
            PatternAction::Decode,
            "an encoded pattern fills the matrix whatever the output holds"
        );
        assert_eq!(
            pattern_action(PatternHeld::Blank, true, true),
            PatternAction::Encode,
            "a blank pattern with an empty output and a matching matrix encodes"
        );
        assert_eq!(
            pattern_action(PatternHeld::Blank, false, true),
            PatternAction::Idle,
            "no room in the output"
        );
        assert_eq!(
            pattern_action(PatternHeld::Blank, true, false),
            PatternAction::Idle,
            "nothing matches"
        );
        assert_eq!(
            pattern_action(PatternHeld::Empty, true, true),
            PatternAction::Idle,
            "no pattern to encode or decode"
        );
    }

    // --- the processing pattern type (slice 29) ---

    #[test]
    fn the_processing_pattern_menu_counts_are_upstreams() {
        assert_eq!(PROCESSING_INPUT, 0, "the input cells lead the layout");
        assert_eq!(PROCESSING_OUTPUT, 9, "nine outputs follow nine inputs");
        assert_eq!(
            PROCESSING_PATTERN_INPUT, 18,
            "the pattern input follows the outputs"
        );
        assert_eq!(
            PROCESSING_PATTERN_OUTPUT, 19,
            "the pattern output follows the input"
        );
        assert_eq!(PROCESSING_VIEW_SLOTS, 34, "the 9x6 menu minus twenty");
        assert_eq!(processing_view_slot(0), 20);
        assert_eq!(processing_view_slot(PROCESSING_VIEW_SLOTS - 1), 53);
    }

    #[test]
    fn the_processing_slots_are_input_output_pattern_then_view() {
        use PatternSlot::{Input, Output, Outside, ProcessingInput, ProcessingOutput, View};
        assert_eq!(processing_slot(0), ProcessingInput(0));
        assert_eq!(processing_slot(8), ProcessingInput(8));
        assert_eq!(processing_slot(9), ProcessingOutput(0));
        assert_eq!(processing_slot(17), ProcessingOutput(8));
        assert_eq!(processing_slot(18), Input);
        assert_eq!(processing_slot(19), Output);
        assert_eq!(processing_slot(20), View(0));
        assert_eq!(processing_slot(53), View(33));
        assert_eq!(processing_slot(54), Outside);
    }

    #[test]
    fn an_encoded_processing_pattern_keeps_its_inputs_and_outputs() {
        let inputs = matrix(&[(0, "minecraft:string", 8), (4, "minecraft:slime_ball", 1)]);
        let outputs = matrix(&[(2, "refinedstorage:processor_binding", 8)]);
        let encoded = EncodedPattern::encode_processing(&inputs, &outputs)
            .expect("a non-empty input and output encode");
        assert_eq!(encoded.pattern_type(), PatternType::Processing);
        assert_eq!(encoded.input().len(), 2, "only filled input cells");
        assert_eq!(encoded.outputs().len(), 1, "only filled output cells");
        assert_eq!(encoded.decode_input(), inputs, "the input cells come back");
        assert_eq!(
            encoded.decode_output(),
            outputs,
            "the output cells come back"
        );
        assert_eq!(
            EncodedPattern::encode_processing(&matrix(&[]), &outputs),
            None,
            "no inputs encode nothing"
        );
        assert_eq!(
            EncodedPattern::encode_processing(&inputs, &matrix(&[])),
            None,
            "no outputs encode nothing"
        );
    }

    #[test]
    fn a_processing_pattern_state_text_round_trips() {
        let encoded = EncodedPattern::encode_processing(
            &matrix(&[(0, "minecraft:string", 8), (4, "minecraft:slime_ball", 1)]),
            &matrix(&[(2, "refinedstorage:processor_binding", 8)]),
        )
        .expect("a non-empty input and output encode");
        let state = encoded.to_state();
        assert!(
            state.starts_with("processing|"),
            "the type prefixes the state: {state}"
        );
        assert_eq!(EncodedPattern::from_state(&state), Some(encoded.clone()));
        assert_eq!(
            encoded.summary(),
            "minecraft:string x8, minecraft:slime_ball x1 -> refinedstorage:processor_binding x8"
        );
        for bad in [
            "processing|",
            "processing||0=minecraft:stick:1",
            "processing|0=minecraft:string:1|",
            "processing|9=minecraft:string:1|0=minecraft:stick:1",
            "processing|0=minecraft:string:0|0=minecraft:stick:1",
            "processing|0=minecraft:string:1;0=minecraft:string:1|0=minecraft:stick:1",
            "processing|0=minecraft:string:1|0=minecraft:stick:1|extra",
        ] {
            assert_eq!(EncodedPattern::from_state(bad), None, "malformed {bad:?}");
        }
        assert_eq!(
            EncodedPattern::from_state("crafting|0=minecraft:string:1|minecraft:stick:1")
                .map(|pattern| pattern.pattern_type()),
            Some(PatternType::Crafting),
            "the crafting text still parses as crafting"
        );
    }

    #[test]
    fn a_pattern_type_round_trips_its_name() {
        for pattern in [PatternType::Crafting, PatternType::Processing] {
            assert_eq!(PatternType::from_name(pattern.as_str()), Some(pattern));
        }
        assert_eq!(
            PatternType::from_name("stonecutter"),
            None,
            "an unported type"
        );
        assert_eq!(PatternType::from_name(""), None);
    }

    // --- slice 30: the storage block's filter --------------------------------

    /// The filter of one diamond entry under `mode`.
    fn diamond_filter(mode: StorageFilterMode) -> StorageFilter {
        StorageFilter::new(vec!["minecraft:diamond".to_owned()], mode)
    }

    #[test]
    fn an_empty_block_filter_allows_everything() {
        let filter = StorageFilter::default();
        assert!(
            filter.allows("minecraft:diamond#0#"),
            "upstream's default filter blocks nothing"
        );
        assert!(filter.allows("minecraft:gold_ingot#0#"));
    }

    #[test]
    fn an_empty_allow_filter_allows_nothing() {
        let filter = StorageFilter::new(Vec::new(), StorageFilterMode::Allow);
        assert!(
            !filter.allows("minecraft:diamond#0#"),
            "upstream Filter.isAllowed under ALLOW with no entries"
        );
    }

    #[test]
    fn a_block_filter_refuses_the_items_it_names() {
        let filter = diamond_filter(StorageFilterMode::Block);
        assert!(
            !filter.allows("minecraft:diamond#0#"),
            "the named item is blocked"
        );
        assert!(
            filter.allows("minecraft:gold_ingot#0#"),
            "another item passes"
        );
    }

    #[test]
    fn an_allow_filter_allows_every_damage_and_component_of_that_item() {
        // Fuzzy mode: the id-only matching this port shipped from slice 30.
        let filter = diamond_filter(StorageFilterMode::Allow).with_fuzzy(true);
        assert!(
            filter.allows("minecraft:diamond#0#"),
            "the named item's plain key"
        );
        assert!(
            filter.allows("minecraft:diamond#3#{Some:1}"),
            "any damage value and components"
        );
        assert!(
            !filter.allows("minecraft:diamond_ore#0#"),
            "a longer id is a different item"
        );
        assert!(
            !filter.allows("minecraft:gold_ingot#0#"),
            "another item is refused"
        );
    }

    #[test]
    fn a_filter_entry_that_names_components_matches_only_them() {
        let entries = vec!["minecraft:diamond#1#".to_owned()];
        let filter = StorageFilter::new(entries, StorageFilterMode::Allow);
        assert!(filter.allows("minecraft:diamond#1#"), "the exact key");
        assert!(
            !filter.allows("minecraft:diamond#0#"),
            "a different damage value is not the entry"
        );
    }

    #[test]
    fn a_filter_mode_round_trips_its_name() {
        for mode in [StorageFilterMode::Allow, StorageFilterMode::Block] {
            assert_eq!(StorageFilterMode::from_name(mode.as_str()), Some(mode));
        }
        assert_eq!(
            StorageFilterMode::from_name("fuzzy"),
            None,
            "an unported mode"
        );
    }

    #[test]
    fn a_filtered_disk_refuses_a_resource_its_filter_does_not_name() {
        let mut disks = vec![
            Disk::<TestItem>::new(CAPACITY_1K)
                .with_filter(diamond_filter(StorageFilterMode::Allow)),
            Disk::new(CAPACITY_1K),
        ];
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:gold_ingot", 1)),
            None,
            "the second disk takes the gold the filtered one refused"
        );
        assert_eq!(disks[0].total(), 0, "the filtered disk refused the gold");
        assert_eq!(disks[1].total(), 1, "the next disk stored it");
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:diamond", 1)),
            None
        );
        assert_eq!(
            disks[0].total(),
            1,
            "the item the filter names goes into the filtered disk first"
        );
        assert_eq!(disks[1].total(), 1, "the unfiltered disk did not take it");
    }

    #[test]
    fn a_filter_gates_insertion_not_extraction() {
        let mut disks = vec![Disk::<TestItem>::new(CAPACITY_1K)];
        assert_eq!(
            insert(&mut disks, TestItem::new("minecraft:gold_ingot", 2)),
            None
        );
        disks[0] = disks[0]
            .clone()
            .with_filter(diamond_filter(StorageFilterMode::Block));
        assert_eq!(
            extract(&mut disks, "minecraft:gold_ingot", 2).map(|taken| taken.count()),
            Some(2),
            "what a block already holds stays extractable"
        );
    }

    // --- slice 48: the drive's and grid's comparator (red first) ------------

    #[test]
    fn the_comparator_scales_a_disk_s_fullness() {
        // Vanilla's container formula: 1 + floor(fullness * 14), 0 when empty.
        assert_eq!(
            fullness_signal(&[Disk::<TestItem>::new(CAPACITY_1K)]),
            0,
            "an empty disk reads 0"
        );
        assert_eq!(
            fullness_signal(&[disk_with("minecraft:gold_ingot", 1)]),
            1,
            "one item in 1,024 is the bottom of the non-zero range"
        );
        assert_eq!(
            fullness_signal(&[disk_with("minecraft:gold_ingot", 512)]),
            8,
            "a half-full disk reads the middle of the range"
        );
        assert_eq!(
            fullness_signal(&[disk_with("minecraft:gold_ingot", CAPACITY_1K as u32)]),
            15,
            "a full disk reads 15"
        );
    }

    #[test]
    fn a_comparator_reads_a_creative_storage_as_full() {
        assert_eq!(
            fullness_signal(&[Disk::<TestItem>::unlimited()]),
            15,
            "a storage with no ceiling is never the reason a comparator reads low"
        );
        let mut with_items = Disk::<TestItem>::unlimited();
        assert_eq!(with_items.insert(TestItem::new("minecraft:diamond", 5)), 5);
        assert_eq!(fullness_signal(&[with_items]), 15);
    }

    #[test]
    fn a_comparator_weights_its_disks_by_capacity() {
        // A full 1k disk beside an empty 4k one: 1,024 of 5,120.
        let disks = [
            disk_with("minecraft:gold_ingot", CAPACITY_1K as u32),
            Disk::<TestItem>::new(CAPACITY_4K),
        ];
        assert_eq!(fullness_signal(&disks), 3);
        // Two half-full 1k disks are still half of the pair.
        let half = disk_with("minecraft:gold_ingot", 512);
        assert_eq!(fullness_signal(&[half.clone(), half]), 8);
    }

    #[test]
    fn a_comparator_clamps_data_past_the_capacity() {
        // A saved component can hold more than the disk's room (the diskcap
        // slice cuts it on the next insert, but a comparator may read first).
        let mut over = Disk::<TestItem>::new(CAPACITY_4K);
        over.set_entries(vec![TestItem::new("minecraft:cobblestone", 5000)]);
        assert_eq!(fullness_signal(&[over]), 15);
    }
}

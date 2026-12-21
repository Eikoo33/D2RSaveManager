//! Use cases (scan, list, search, export, archive, back up, configure), the inbound ports their
//! adapters use (`inbound`), the facade that wires the use cases behind them (`facade`) and the
//! outbound ports (traits) they need: `SaveStore`,
//! `HistoryStore<T>` (a history of the scans or of the copies, in a file), `GameProcess`, `Clock`,
//! `GitClient`, `SettingsStore`, `BackupTarget`, `FolderOpener`, `CollectionStore`. Also holds the typed business errors and their
//! messages; their presentation (HTTP status, API DTOs, JSON dates) belongs to `d2r-http`.

pub mod archive;
pub mod backup;
pub mod collection;
pub mod data;
pub mod error_chain;
pub mod error_messages;
pub mod exclusive_work;
pub mod export;
pub mod facade;
pub mod favourites;
pub mod folder_opener;
pub mod game_process;
pub mod history;
pub mod inbound;
pub mod item_move;
pub mod logs;
pub mod models;
pub mod page_size;
pub mod save_files;
pub mod save_store;
pub mod saves_write_lock;
pub mod scan;
pub mod settings;
pub mod storage_layout;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod time;

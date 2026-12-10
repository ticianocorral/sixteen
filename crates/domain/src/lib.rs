//! Domain layer: ROM identity, catalogue and No-Intro naming. No SDL.

pub mod catalog;
pub mod cheats;
pub mod fsutil;
pub mod infos;
pub mod library;
pub mod nointro;
pub mod rom;
pub mod sixt;

pub use catalog::{Catalog, CatalogEntry, CatalogError, Order, RomRow};
pub use cheats::{for_title as cheats_for_title, is_valid_code as is_valid_cheat_code, CheatDef};
pub use infos::InfosData;
pub use library::{scan, ScannedRom, ROM_EXTS};
pub use nointro::{NoIntroDat, NoIntroError};
pub use rom::{Mapper, RomError, RomId};

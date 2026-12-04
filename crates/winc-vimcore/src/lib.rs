//! `vimcore` 与 Winc 文本模型之间的适配层。

pub mod buffer;
pub mod document;
pub mod host;

pub use buffer::Buffer;
pub use host::Host;

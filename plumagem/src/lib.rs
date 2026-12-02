#![warn(rust_2018_idioms)]
// If no backend is enabled, a large portion of the codebase is unused.
// So silence this useless warning for the CI.
#![cfg_attr(
    not(any(feature = "winit", feature = "x11", feature = "udev")),
    allow(dead_code, unused_imports)
)]

#[cfg(any(feature = "udev", feature = "xwayland"))]
pub mod area;
pub mod falhas;
pub mod bloqueio;
pub mod captura;
#[cfg(feature = "udev")]
pub mod controle;
pub mod cursor;
pub mod desenho;
pub mod drawing;
pub mod focus;
pub mod fundo;
pub mod input_handler;
pub mod janelas;
pub mod metricas;
pub mod ninho;
pub mod painel;
pub mod render;
pub mod shell;
pub mod state;
#[cfg(feature = "udev")]
pub mod udev;
#[cfg(feature = "winit")]
pub mod winit;
#[cfg(feature = "x11")]
pub mod x11;

pub use state::{AnvilState, ClientState};

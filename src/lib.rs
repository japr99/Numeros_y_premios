//! Generador de Números Premios — librería (lógica + UI).
//!
//! El binario (`main.rs`) sólo lanza la ventana; toda la lógica vive aquí
//! para poder probarla con `cargo test`.
//!
//! Port del script Python "import random v13.py" (JAPR 2023-v1.0 original;
//! esta versión Rust es JAPR 2027 - v1.1):
//! genera una numeración (0-padded) del inicio al fin, extrae una cantidad
//! de premios al azar (sin repetir), y opcionalmente desordena la lista
//! principal y/o los premios. Todo se guarda en el Escritorio.

pub mod config;
pub mod numeros;
pub mod ui;
// SPDX-License-Identifier: GPL-3.0-or-later
//! Contadores de desempenho dos apps, ligados só com /run/ararinha/metricas
//! (o teste automático cria) ou ARARINHA_METRICAS=1. A cada 5 s gravam o
//! acumulado em $XDG_RUNTIME_DIR/penas-metricas-<app>.txt.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

static LIGADO: AtomicBool = AtomicBool::new(false);
static APP: OnceLock<String> = OnceLock::new();
static QUADROS: AtomicU64 = AtomicU64::new(0);
static IGUAIS: AtomicU64 = AtomicU64::new(0);
static NS_APP: AtomicU64 = AtomicU64::new(0);
static NS_TOTAL: AtomicU64 = AtomicU64::new(0);
static NS_PIOR: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

pub(crate) fn iniciar(app_id: &str) {
    let ligado = std::env::var("ARARINHA_METRICAS").map(|v| v == "1").unwrap_or(false)
        || std::path::Path::new("/run/ararinha/metricas").exists();
    LIGADO.store(ligado, Relaxed);
    let _ = APP.set(app_id.to_string());
}

/// Um quadro: tempo do desenho do app, tempo total, bytes enviados e se
/// saiu igual ao anterior (nada enviado).
pub(crate) fn quadro(ns_app: u64, ns_total: u64, bytes: u64, igual: bool) {
    if !LIGADO.load(Relaxed) {
        return;
    }
    QUADROS.fetch_add(1, Relaxed);
    if igual {
        IGUAIS.fetch_add(1, Relaxed);
    }
    NS_APP.fetch_add(ns_app, Relaxed);
    NS_TOTAL.fetch_add(ns_total, Relaxed);
    NS_PIOR.fetch_max(ns_total, Relaxed);
    BYTES.fetch_add(bytes, Relaxed);
    static ULTIMA: Mutex<Option<Instant>> = Mutex::new(None);
    let Ok(mut u) = ULTIMA.lock() else { return };
    if u.map(|t| t.elapsed() < Duration::from_secs(5)).unwrap_or(false) {
        return;
    }
    *u = Some(Instant::now());
    let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") else { return };
    let q = QUADROS.load(Relaxed).max(1);
    let t = format!(
        "quadros {}\niguais {}\nms_app_medio {:.3}\nms_medio {:.3}\nms_pior {:.3}\nbytes_enviados {}\n",
        QUADROS.load(Relaxed),
        IGUAIS.load(Relaxed),
        NS_APP.load(Relaxed) as f64 / q as f64 / 1e6,
        NS_TOTAL.load(Relaxed) as f64 / q as f64 / 1e6,
        NS_PIOR.load(Relaxed) as f64 / 1e6,
        BYTES.load(Relaxed),
    );
    let app = APP.get().map(String::as_str).unwrap_or("app");
    let _ = std::fs::write(std::path::Path::new(&dir).join(format!("penas-metricas-{app}.txt")), t);
}

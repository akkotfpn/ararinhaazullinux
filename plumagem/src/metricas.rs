// SPDX-License-Identifier: GPL-3.0-or-later
//! Contadores de desempenho da Plumagem, ligados só quando existe
//! /run/ararinha/metricas (o teste automático cria) ou ARARINHA_METRICAS=1.
//! A cada 5 s grava o acumulado em $XDG_RUNTIME_DIR/plumagem-metricas.txt.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

static LIGADO: AtomicBool = AtomicBool::new(false);
/// Quadros desenhados de verdade (com dano) e pedidos sem nada novo.
pub static QUADROS: AtomicU64 = AtomicU64::new(0);
pub static SEM_DANO: AtomicU64 = AtomicU64::new(0);
/// Tempo total montando e desenhando quadros (ns) e o pior quadro.
pub static NS_QUADRO: AtomicU64 = AtomicU64::new(0);
pub static NS_PIOR: AtomicU64 = AtomicU64::new(0);
/// Buffers da interface (barra, menu, área de trabalho...) refeitos na CPU.
pub static BUFFERS_REFEITOS: AtomicU64 = AtomicU64::new(0);
/// Bytes copiados da GPU para a CPU (capturas e compartilhar a tela).
pub static BYTES_LIDOS: AtomicU64 = AtomicU64::new(0);
/// Vezes que o timer periódico acordou.
pub static ACORDADAS: AtomicU64 = AtomicU64::new(0);

pub fn iniciar() {
    let ligado = std::env::var("ARARINHA_METRICAS").map(|v| v == "1").unwrap_or(false)
        || std::path::Path::new("/run/ararinha/metricas").exists();
    LIGADO.store(ligado, Relaxed);
}

#[inline]
pub fn ligado() -> bool {
    LIGADO.load(Relaxed)
}

/// Registra um quadro (tempo e se teve dano).
pub fn quadro(inicio: Instant, desenhou: bool) {
    if !ligado() {
        return;
    }
    let ns = inicio.elapsed().as_nanos() as u64;
    if desenhou {
        QUADROS.fetch_add(1, Relaxed);
    } else {
        SEM_DANO.fetch_add(1, Relaxed);
    }
    NS_QUADRO.fetch_add(ns, Relaxed);
    NS_PIOR.fetch_max(ns, Relaxed);
    gravar_se_hora();
}

#[inline]
pub fn contar(c: &AtomicU64, n: u64) {
    if ligado() {
        c.fetch_add(n, Relaxed);
    }
}

pub fn gravar_se_hora() {
    if !ligado() {
        return;
    }
    use std::sync::Mutex;
    static ULTIMA: Mutex<Option<Instant>> = Mutex::new(None);
    let Ok(mut u) = ULTIMA.lock() else { return };
    if u.map(|t| t.elapsed() < Duration::from_secs(5)).unwrap_or(false) {
        return;
    }
    *u = Some(Instant::now());
    gravar();
}

/// Grava o relatório (também chamado pelo timer, para contar o tempo parado).
pub fn gravar() {
    if !ligado() {
        return;
    }
    let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") else { return };
    let q = QUADROS.load(Relaxed);
    let total = q + SEM_DANO.load(Relaxed);
    let medio = NS_QUADRO.load(Relaxed) / total.max(1);
    let t = format!(
        "quadros {q}\nsem_dano {}\nms_medio {:.3}\nms_pior {:.3}\nbuffers_refeitos {}\nbytes_lidos {}\nacordadas {}\n",
        SEM_DANO.load(Relaxed),
        medio as f64 / 1e6,
        NS_PIOR.load(Relaxed) as f64 / 1e6,
        BUFFERS_REFEITOS.load(Relaxed),
        BYTES_LIDOS.load(Relaxed),
        ACORDADAS.load(Relaxed),
    );
    let p = std::path::Path::new(&dir).join("plumagem-metricas.txt");
    let _ = std::fs::write(p, t);
}

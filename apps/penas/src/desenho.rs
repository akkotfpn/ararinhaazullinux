// SPDX-License-Identifier: GPL-3.0-or-later
//! Desenho em memória das Penas (cópia do desenho da Plumagem, sem as partes
//! do compositor). Pixels RGBA com alfa pré-multiplicado.

use std::{cell::RefCell, collections::HashMap};

/// Cor em RGBA (0–255), sem pré-multiplicar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cor(pub u8, pub u8, pub u8, pub u8);

impl Cor {
    pub const fn hex(rgb: u32) -> Cor {
        Cor((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255)
    }
    pub const fn com_alfa(self, a: u8) -> Cor {
        Cor(self.0, self.1, self.2, a)
    }
}

pub mod tema {
    //! Cores do tema Spix (`arte/temas/spix.toml`). Claro ou escuro conforme `tema = claro | escuro` em
    //! ~/.config/plumagem/plumagem.conf (a Penas relê quando o arquivo muda).
    use super::Cor;
    use std::sync::atomic::{AtomicBool, Ordering};

    static ESCURO: AtomicBool = AtomicBool::new(false);

    pub fn escuro() -> bool {
        ESCURO.load(Ordering::Relaxed)
    }
    pub fn definir_escuro(sim: bool) {
        ESCURO.store(sim, Ordering::Relaxed);
    }

    macro_rules! cores {
        ($($(#[$doc:meta])* $nome:ident = $claro:expr, $esc:expr;)*) => {
            $(
                $(#[$doc])*
                #[allow(non_snake_case)]
                pub fn $nome() -> Cor {
                    if escuro() { Cor::hex($esc) } else { Cor::hex($claro) }
                }
            )*
        };
    }

    /// Cores de destaque que a pessoa pode escolher: nome e, para claro e
    /// escuro, (destaque, forte, suave).
    pub const DESTAQUES: [(&str, [u32; 3], [u32; 3]); 6] = [
        ("azul", [0x2B7BC4, 0x1E5FA3, 0xD6E8F7], [0x3B8DD8, 0x5AA8EC, 0x163A5E]),
        ("verde", [0x2E8B57, 0x1F6B42, 0xD5EFE0], [0x3FAE6F, 0x62C98C, 0x173D2A]),
        ("roxo", [0x7B4FC9, 0x5E37A6, 0xE6DCF7], [0x9670DC, 0xB091E8, 0x2E2150]),
        ("laranja", [0xD9731A, 0xB35A0C, 0xFAE3CF], [0xE88B3A, 0xF0A562, 0x45290F]),
        ("rosa", [0xC94A86, 0xA3336A, 0xF6D9E7], [0xDC6CA0, 0xE88EB7, 0x47203A]),
        ("grafite", [0x4A5A6A, 0x34414E, 0xE1E6EB], [0x8EA0B2, 0xAAB9C8, 0x24303D]),
    ];

    static DESTAQUE_ATUAL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// Escolhe a cor de destaque pelo nome ("azul", "verde"...).
    pub fn definir_destaque(nome: &str) {
        let i = DESTAQUES.iter().position(|d| d.0 == nome).unwrap_or(0);
        DESTAQUE_ATUAL.store(i, Ordering::Relaxed);
    }

    pub fn destaque_atual() -> &'static str {
        DESTAQUES[DESTAQUE_ATUAL.load(Ordering::Relaxed).min(DESTAQUES.len() - 1)].0
    }

    fn destaque(k: usize) -> Cor {
        let d = &DESTAQUES[DESTAQUE_ATUAL.load(Ordering::Relaxed).min(DESTAQUES.len() - 1)];
        Cor::hex(if escuro() { d.2[k] } else { d.1[k] })
    }

    /// Cor de destaque (botões principais, seleção).
    #[allow(non_snake_case)]
    pub fn DESTAQUE() -> Cor {
        destaque(0)
    }
    #[allow(non_snake_case)]
    pub fn DESTAQUE_FORTE() -> Cor {
        destaque(1)
    }
    #[allow(non_snake_case)]
    pub fn DESTAQUE_SUAVE() -> Cor {
        destaque(2)
    }

    cores! {
        FUNDO = 0xF4F7FA, 0x0B1A2E;
        SUPERFICIE = 0xFFFFFF, 0x152A44;
        SUPERFICIE_ALTA = 0xEAF0F5, 0x1A3150;
        TEXTO = 0x0B1A2E, 0xEAF2F9;
        TEXTO_SECUNDARIO = 0x4A5A6A, 0x9FB3C6;
        BORDA = 0xD3DDE6, 0x24405F;
        ERRO = 0xC2413B, 0xE06A63;
        /// Fundo das janelas e dos cartões.
        JANELA = 0xFFFFFF, 0x10223A;
        /// Branco de verdade (texto sobre o destaque), nos dois temas.
        BRANCO = 0xFFFFFF, 0xFFFFFF;
    }
}

/// A área de desenho de uma janela. Quem desenha usa coordenadas lógicas
/// (as da janela); com a escala da tela (125%, 150%...) os pixels de
/// verdade são `z` vezes mais, e tudo sai nítido no tamanho certo.
pub struct Tela {
    /// Tamanho em pixels de verdade.
    pub largura: i32,
    pub altura: i32,
    /// Escala: pixels de verdade por unidade lógica.
    pub z: f32,
    px: Vec<u8>,
}

impl Tela {
    /// Limpa a tela com uma cor sólida.
    pub fn limpar(&mut self, cor: Cor) {
        let a = cor.3 as f32 / 255.0;
        let p = [
            (cor.2 as f32 * a) as u8,
            (cor.1 as f32 * a) as u8,
            (cor.0 as f32 * a) as u8,
            cor.3,
        ];
        for px in self.px.chunks_exact_mut(4) {
            px.copy_from_slice(&p);
        }
    }

    /// Copia para um buffer wl_shm ARGB8888 (bytes B, G, R, A): os pixels
    /// já estão nessa ordem, é uma cópia direta.
    pub fn copiar_para_argb(&self, destino: &mut [u8]) {
        let n = destino.len().min(self.px.len());
        destino[..n].copy_from_slice(&self.px[..n]);
    }

    pub fn nova(largura: i32, altura: i32) -> Tela {
        Self::nova_com_escala(largura, altura, 1.0)
    }

    /// Tela com `largura` × `altura` pixels de verdade e escala `z`.
    pub fn nova_com_escala(largura: i32, altura: i32, z: f32) -> Tela {
        let (l, a) = (largura.max(1), altura.max(1));
        Tela { largura: l, altura: a, z: z.max(0.5), px: vec![0; (l * a * 4) as usize] }
    }

    /// Tamanho lógico (o que os apps usam para o layout).
    pub fn largura_logica(&self) -> f32 {
        self.largura as f32 / self.z
    }
    pub fn altura_logica(&self) -> f32 {
        self.altura as f32 / self.z
    }

    /// Preenche os pixels [s0, s1) da linha `py` com cobertura total.
    fn cheio(&mut self, py: i32, s0: i32, s1: i32, cor: Cor) {
        let i0 = ((py * self.largura + s0) * 4) as usize;
        let i1 = ((py * self.largura + s1) * 4) as usize;
        let linha = &mut self.px[i0..i1];
        if cor.3 == 255 {
            let p = [cor.2, cor.1, cor.0, 255];
            for q in linha.chunks_exact_mut(4) {
                q.copy_from_slice(&p);
            }
        } else if cor.3 > 0 {
            let a = cor.3 as u32;
            let inv = 255 - a;
            let c = [cor.2 as u32 * a, cor.1 as u32 * a, cor.0 as u32 * a, 255 * a];
            for q in linha.chunks_exact_mut(4) {
                for k in 0..4 {
                    q[k] = ((c[k] + q[k] as u32 * inv + 127) / 255) as u8;
                }
            }
        }
    }

    /// Mistura um pixel com cobertura `cob` (0.0–1.0).
    #[inline]
    fn misturar(&mut self, x: i32, y: i32, cor: Cor, cob: f32) {
        if x < 0 || y < 0 || x >= self.largura || y >= self.altura || cob <= 0.0 {
            return;
        }
        let a = (cor.3 as f32 / 255.0) * cob.min(1.0);
        if a <= 0.0 {
            return;
        }
        let i = ((y * self.largura + x) * 4) as usize;
        let inv = 1.0 - a;
        let p = &mut self.px[i..i + 4];
        // Guardado como B, G, R, A (o formato do wl_shm): a janela vai
        // para o compositor sem trocar os canais.
        p[0] = (cor.2 as f32 * a + p[0] as f32 * inv).round() as u8;
        p[1] = (cor.1 as f32 * a + p[1] as f32 * inv).round() as u8;
        p[2] = (cor.0 as f32 * a + p[2] as f32 * inv).round() as u8;
        p[3] = (255.0 * a + p[3] as f32 * inv).round() as u8;
    }

    /// Retângulo com cantos arredondados e borda suavizada.
    pub fn retangulo(&mut self, x: f32, y: f32, l: f32, a: f32, raio: f32, cor: Cor) {
        let z = self.z;
        self.retangulo_px(x * z, y * z, l * z, a * z, raio * z, cor);
    }

    fn retangulo_px(&mut self, x: f32, y: f32, l: f32, a: f32, raio: f32, cor: Cor) {
        if l <= 0.0 || a <= 0.0 {
            return;
        }
        let r = raio.min(l / 2.0).min(a / 2.0).max(0.0);
        let (x0, y0) = (x.floor() as i32, y.floor() as i32);
        let (x1, y1) = ((x + l).ceil() as i32, (y + a).ceil() as i32);
        let (cx, cy) = (x + l / 2.0, y + a / 2.0);
        let (hx, hy) = (l / 2.0 - r, a / 2.0 - r);
        let (lx0, lx1) = (x0.max(0), x1.min(self.largura));
        for py in y0.max(0)..y1.min(self.altura) {
            // Miolo da linha: cobertura total, preenchido de uma vez (sem a
            // distância com raiz quadrada por pixel). Só as bordas e os
            // cantos passam pela conta suavizada.
            let pyf = py as f32;
            let (s0, s1) = if !(pyf >= y && pyf + 1.0 <= y + a) {
                (lx1, lx1)
            } else if pyf >= y + r && pyf + 1.0 <= y + a - r {
                ((x.ceil() as i32).max(lx0), ((x + l).floor() as i32).min(lx1))
            } else {
                (((x + r).ceil() as i32).max(lx0), ((x + l - r).floor() as i32).min(lx1))
            };
            let (s0, s1) = if s1 > s0 { (s0, s1) } else { (lx1, lx1) };
            if s1 > s0 {
                self.cheio(py, s0, s1, cor);
            }
            for px in (lx0..s0).chain(s1..lx1) {
                // Distância com sinal até um retângulo arredondado.
                let qx = ((px as f32 + 0.5 - cx).abs() - hx).max(0.0);
                let qy = ((py as f32 + 0.5 - cy).abs() - hy).max(0.0);
                let dentro_x = (px as f32 + 0.5 - cx).abs() - hx;
                let dentro_y = (py as f32 + 0.5 - cy).abs() - hy;
                let d = (qx * qx + qy * qy).sqrt() + dentro_x.max(dentro_y).min(0.0) - r;
                let cob = (0.5 - d).clamp(0.0, 1.0);
                // Bordas retas sem cantos: recorta pela área do pixel.
                let cob_x = ((px as f32 + 1.0).min(x + l) - (px as f32).max(x)).clamp(0.0, 1.0);
                let cob_y = ((py as f32 + 1.0).min(y + a) - (py as f32).max(y)).clamp(0.0, 1.0);
                self.misturar(px, py, cor, cob.min(cob_x).min(cob_y));
            }
        }
    }

    /// Segmento de reta com espessura (para desenhar ícones simples).
    pub fn linha(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, esp: f32, cor: Cor) {
        let z = self.z;
        self.linha_px(x0 * z, y0 * z, x1 * z, y1 * z, esp * z, cor);
    }

    fn linha_px(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, esp: f32, cor: Cor) {
        let (minx, maxx) = (x0.min(x1) - esp, x0.max(x1) + esp);
        let (miny, maxy) = (y0.min(y1) - esp, y0.max(y1) + esp);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let comp2 = (dx * dx + dy * dy).max(1e-6);
        for py in (miny.floor() as i32).max(0)..(maxy.ceil() as i32).min(self.altura) {
            for px in (minx.floor() as i32).max(0)..(maxx.ceil() as i32).min(self.largura) {
                let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
                let t = (((fx - x0) * dx + (fy - y0) * dy) / comp2).clamp(0.0, 1.0);
                let (qx, qy) = (x0 + t * dx - fx, y0 + t * dy - fy);
                let d = (qx * qx + qy * qy).sqrt() - esp / 2.0;
                self.misturar(px, py, cor, (0.5 - d).clamp(0.0, 1.0));
            }
        }
    }

    /// Contorno de retângulo (1 linha de cada lado).
    pub fn contorno(&mut self, x: f32, y: f32, l: f32, a: f32, esp: f32, cor: Cor) {
        self.linha(x, y, x + l, y, esp, cor);
        self.linha(x, y + a, x + l, y + a, esp, cor);
        self.linha(x, y, x, y + a, esp, cor);
        self.linha(x + l, y, x + l, y + a, esp, cor);
    }

    /// Copia uma imagem RGBA (não pré-multiplicada) para a posição dada.
    pub fn imagem(&mut self, x: i32, y: i32, img: &image::RgbaImage) {
        let z = self.z;
        if (z - 1.0).abs() < 0.001 {
            for (ix, iy, p) in img.enumerate_pixels() {
                let c = Cor(p[0], p[1], p[2], 255);
                self.misturar(x + ix as i32, y + iy as i32, c, p[3] as f32 / 255.0);
            }
            return;
        }
        // Com escala: amostra bilinear direto na posição de verdade.
        let (iw, ih) = (img.width() as f32, img.height() as f32);
        let (x0, y0) = ((x as f32 * z).round() as i32, (y as f32 * z).round() as i32);
        let (dw, dh) = ((iw * z).round() as i32, (ih * z).round() as i32);
        for dy in 0..dh {
            let py = y0 + dy;
            if py < 0 || py >= self.altura {
                continue;
            }
            let sy = ((dy as f32 + 0.5) / z - 0.5).clamp(0.0, ih - 1.0);
            let (sy0, fy) = (sy.floor() as u32, sy.fract());
            let sy1 = (sy0 + 1).min(img.height() - 1);
            for dx in 0..dw {
                let px = x0 + dx;
                if px < 0 || px >= self.largura {
                    continue;
                }
                let sx = ((dx as f32 + 0.5) / z - 0.5).clamp(0.0, iw - 1.0);
                let (sx0, fx) = (sx.floor() as u32, sx.fract());
                let sx1 = (sx0 + 1).min(img.width() - 1);
                let mut acc = [0.0f32; 4];
                for (ax, ay, w) in [(sx0, sy0, (1.0 - fx) * (1.0 - fy)), (sx1, sy0, fx * (1.0 - fy)), (sx0, sy1, (1.0 - fx) * fy), (sx1, sy1, fx * fy)] {
                    let p = img.get_pixel(ax, ay);
                    let a = p[3] as f32 * w;
                    acc[0] += p[0] as f32 * a;
                    acc[1] += p[1] as f32 * a;
                    acc[2] += p[2] as f32 * a;
                    acc[3] += a;
                }
                if acc[3] > 0.0 {
                    let c = Cor((acc[0] / acc[3]) as u8, (acc[1] / acc[3]) as u8, (acc[2] / acc[3]) as u8, 255);
                    self.misturar(px, py, c, acc[3] / 255.0);
                }
            }
        }
    }

    /// Escreve texto com a linha de base em `y`. Devolve a largura usada.
    pub fn texto(&mut self, x: f32, y: f32, tamanho: f32, cor: Cor, texto: &str) -> f32 {
        let z = self.z;
        self.texto_px(x * z, y * z, tamanho * z, cor, texto) / z
    }

    fn texto_px(&mut self, x: f32, y: f32, tamanho: f32, cor: Cor, texto: &str) -> f32 {
        let mut caneta = x;
        com_fonte(|fonte| {
            for ch in texto.chars() {
                let g = fonte.glifo(ch, tamanho);
                let gx = (caneta + g.xmin as f32).round() as i32;
                let gy = (y - g.ymin as f32 - g.altura as f32).round() as i32;
                for row in 0..g.altura {
                    for col in 0..g.largura {
                        let v = g.cobertura[row * g.largura + col];
                        if v > 0 {
                            self.misturar(gx + col as i32, gy + row as i32, cor, reforco(v));
                        }
                    }
                }
                caneta += g.avanco;
            }
        });
        caneta - x
    }

    /// Texto com um halo claro atrás, como os títulos do Aero no Windows 7:
    /// continua legível sobre qualquer fundo.
    pub fn texto_com_brilho(&mut self, x: f32, y: f32, tamanho: f32, cor: Cor, texto: &str) -> f32 {
        // Halo leve: forte demais, deixa letras pequenas borradas.
        let halo = if tema::escuro() { Cor(0, 0, 0, 70) } else { tema::BRANCO().com_alfa(45) };
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            self.texto(x + dx, y + dy, tamanho, halo, texto);
        }
        self.texto(x, y, tamanho, cor, texto)
    }

    /// Preenche um polígono (com suavização por subamostras).
    pub fn poligono(&mut self, pontos: &[(f32, f32)], cor: Cor) {
        let z = self.z;
        if (z - 1.0).abs() < 0.001 {
            return self.poligono_px(pontos, cor);
        }
        let p: Vec<(f32, f32)> = pontos.iter().map(|(x, y)| (x * z, y * z)).collect();
        self.poligono_px(&p, cor);
    }

    fn poligono_px(&mut self, pontos: &[(f32, f32)], cor: Cor) {
        if pontos.len() < 3 {
            return;
        }
        let minx = pontos.iter().map(|p| p.0).fold(f32::MAX, f32::min).floor().max(0.0) as i32;
        let maxx = pontos.iter().map(|p| p.0).fold(f32::MIN, f32::max).ceil().min(self.largura as f32) as i32;
        let miny = pontos.iter().map(|p| p.1).fold(f32::MAX, f32::min).floor().max(0.0) as i32;
        let maxy = pontos.iter().map(|p| p.1).fold(f32::MIN, f32::max).ceil().min(self.altura as f32) as i32;
        const N: i32 = 4;
        for py in miny..maxy {
            for px in minx..maxx {
                let mut dentro = 0;
                for sy in 0..N {
                    for sx in 0..N {
                        let fx = px as f32 + (sx as f32 + 0.5) / N as f32;
                        let fy = py as f32 + (sy as f32 + 0.5) / N as f32;
                        let mut c = false;
                        let mut j = pontos.len() - 1;
                        for i in 0..pontos.len() {
                            let (xi, yi) = pontos[i];
                            let (xj, yj) = pontos[j];
                            if (yi > fy) != (yj > fy) && fx < (xj - xi) * (fy - yi) / (yj - yi) + xi {
                                c = !c;
                            }
                            j = i;
                        }
                        if c {
                            dentro += 1;
                        }
                    }
                }
                self.misturar(px, py, cor, dentro as f32 / (N * N) as f32);
            }
        }
    }

    /// Pinta um pixel (mistura por cima).
    pub fn pintar(&mut self, x: i32, y: i32, cor: Cor) {
        let z = self.z;
        if (z - 1.0).abs() < 0.001 {
            return self.misturar(x, y, cor, 1.0);
        }
        let (x0, y0) = ((x as f32 * z).floor() as i32, (y as f32 * z).floor() as i32);
        let (x1, y1) = (((x + 1) as f32 * z).floor() as i32, ((y + 1) as f32 * z).floor() as i32);
        for py in y0..y1.max(y0 + 1) {
            for px in x0..x1.max(x0 + 1) {
                self.misturar(px, py, cor, 1.0);
            }
        }
    }

    /// Pixels crus (BGRA pré-multiplicado, a ordem do wl_shm ARGB8888).
    pub fn pixels(&self) -> &[u8] {
        &self.px
    }
}


/// Largura do texto em pixels.
/// Cobertura do glifo com "gama" de texto: as bordas finas ficam mais
/// cheias e o texto pequeno fica mais nítido e escuro (sem isso, a Inter
/// rasterizada sem hinting parece clara e fina).
fn reforco(v: u8) -> f32 {
    static TABELA: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    TABELA.get_or_init(|| {
        let mut t = [0.0f32; 256];
        for (i, x) in t.iter_mut().enumerate() {
            *x = (i as f32 / 255.0).powf(0.72);
        }
        t
    })[v as usize]
}

pub fn medir(tamanho: f32, texto: &str) -> f32 {
    let mut l = 0.0;
    com_fonte(|fonte| {
        for ch in texto.chars() {
            l += fonte.glifo(ch, tamanho).avanco;
        }
    });
    l
}

/// Corta o texto com "…" para caber em `max` pixels.
pub fn encurtar(tamanho: f32, texto: &str, max: f32) -> String {
    if medir(tamanho, texto) <= max {
        return texto.to_string();
    }
    let mut s: String = texto.to_string();
    while !s.is_empty() {
        s.pop();
        let t = format!("{}…", s.trim_end());
        if medir(tamanho, &t) <= max {
            return t;
        }
    }
    String::new()
}

struct Glifo {
    xmin: i32,
    ymin: i32,
    largura: usize,
    altura: usize,
    avanco: f32,
    cobertura: Vec<u8>,
}

struct Fonte {
    fonte: fontdue::Font,
    cache: HashMap<(char, u32), Glifo>,
}

impl Fonte {
    fn glifo(&mut self, ch: char, tamanho: f32) -> &Glifo {
        let chave = (ch, (tamanho * 10.0) as u32);
        let fonte = &self.fonte;
        self.cache.entry(chave).or_insert_with(|| {
            let (m, cobertura) = fonte.rasterize(ch, tamanho);
            Glifo {
                xmin: m.xmin,
                ymin: m.ymin,
                largura: m.width,
                altura: m.height,
                avanco: m.advance_width,
                cobertura,
            }
        })
    }
}

/// Fontes procuradas, na ordem: Inter (interface), JetBrains Mono, DejaVu.
const CAMINHOS_FONTE: &[&str] = &[
    "/usr/share/fonts/inter/InterVariable.ttf",
    "/usr/share/fonts/inter/Inter-Regular.ttf",
    "/usr/share/fonts/jetbrains-mono/JetBrainsMono-Regular.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
];

thread_local! {
    static FONTE: RefCell<Option<Option<Fonte>>> = const { RefCell::new(None) };
}

fn com_fonte(f: impl FnOnce(&mut Fonte)) {
    FONTE.with(|celula| {
        let mut celula = celula.borrow_mut();
        let fonte = celula.get_or_insert_with(|| {
            for caminho in CAMINHOS_FONTE {
                if let Ok(bytes) = std::fs::read(caminho) {
                    match fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()) {
                        Ok(fonte) => {
                            
                            return Some(Fonte { fonte, cache: HashMap::new() });
                        }
                        Err(e) => eprintln!("penas: fonte inválida {caminho}: {e}"),
                    }
                }
            }
            eprintln!("penas: nenhuma fonte encontrada; a interface fica sem texto");
            None
        });
        if let Some(fonte) = fonte.as_mut() {
            f(fonte);
        }
    });
}

/// Imagem RGBA pronta para desenhar com [`Tela::imagem`].
pub type Imagem = image::RgbaImage;

/// Imagem PNG embutida, redimensionada para `largura` x `altura`.
pub fn icone(png: &[u8], largura: u32, altura: u32) -> Option<image::RgbaImage> {
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?.to_rgba8();
    Some(image::imageops::resize(&img, largura, altura, image::imageops::FilterType::Triangle))
}
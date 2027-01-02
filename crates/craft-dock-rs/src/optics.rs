// ELITE · craft-dock-rs — optics.rs (v156 / Commit 4). A NORMALIZAÇÃO
// ÓPTICA DOS ÍCONES: todo ícone carregado em arquivo na dock passa por
// este funil ANTES de virar textura — a cura do "H" do Hytale Launcher
// (silhueta solta, espremida num canto do slot, sumindo contra a pílula
// escura) sem tocar nos ícones cheios (Firefox/Thunar continuam nus).
//
// O CONTRATO (a dose v156):
//   · ALPHA-TRIM — a bounding box REAL dos pixels com alpha > 16 descarta
//     as margens transparentes excessivas que os caches de ícone trazem
//     (o AppImage/PE de era carregava dezenas de px de borda vazia);
//   · ESCALA 80% — o glifo recortado é redimensionado proporcionalmente
//     para ocupar 80% do slot útil (a maiúscula do máximo entre largura
//     e altura), centralizado geometricamente em (w/2, h/2) — o mesmo
//     respiro óptico de fábrica para todo e qualquer ícone;
//   · DENSIDADE < 0.45 → SQUIRCLE — pixels_opacos/área_do_bbox abaixo de
//     0.45 denuncia a SILHUETA SEM BASE (o "H" do Hytale): a dock desenha
//     automaticamente um squircle sutil de fundo (border-radius de 22%,
//     preenchimento neutro translúcido + 1px de borda interna — a mesma
//     luz `elite-border-inner` da folha mestra) para ancorar o glifo.
//     Densidade >= 0.45 (ícone cheio) permanece SEM fundo extra;
//   · NITIDEZ — a rasterização em si (SVG × scale_factor do monitor) mora
//     na camada de UI (ui.rs), que entrega a textura de entrada JÁ no
//     tamanho nativo `ICON_SIZE × scale`; este módulo é std-only e roda
//     os mesmos bytes em qualquer lugar (CI incluída — a lei do degrau).

/// O piso de alfa: pixels com alpha <= 16 são transparentes para TODOS
/// os cálculos (trim, densidade, blit). 16/255 ≈ 6% — abaixo do olho.
pub const ALPHA_FLOOR: u8 = 16;

/// A fração do slot útil que o glifo recortado ocupa no eixo maior.
pub const GLYPH_FILL: f32 = 0.80;

/// O limiar de densidade (pixels opacos / área do bbox) que separa a
/// silhueta sem base (→ squircle) do ícone cheio (→ sem fundo).
pub const DENSITY_SQUIRCLE: f32 = 0.45;

/// O border-radius do squircle, como fração do lado do slot (22%).
pub const SQUIRCLE_RADIUS: f32 = 0.22;

/// A bounding box dos pixels com alpha > `ALPHA_FLOOR` (coordenadas
/// exclusivas: x1/y1 são o primeiro pixel FORA da caixa).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trim {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
}

impl Trim {
    pub fn w(&self) -> u32 {
        self.x1 - self.x0
    }
    pub fn h(&self) -> u32 {
        self.y1 - self.y0
    }
    pub fn area(&self) -> u32 {
        self.w() * self.h()
    }
}

/// A paleta do squircle: preenchimento neutro translúcido + a borda
/// interna de 1px (RGBA reto). A UI passa a harmonizada com o tema; o
/// `tema_da_casa()` espelha os tokens da folha mestra (a luz
/// `elite-border-inner` rgba(255,255,255,0.12) da pílula da dock).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SquircleStyle {
    /// preenchimento neutro translúcido (branco a ~7% — lê-se contra a
    /// obsidiana da pílula sem virar um azulejo claro)
    pub fill: [u8; 4],
    /// a borda interna de 1px (branco a 12% — o token elite-border-inner)
    pub border: [u8; 4],
}

impl SquircleStyle {
    /// Os tons da casa: a MESMA família de luz da pílula (a folha
    /// mestra define elite-border-inner rgba(255,255,255,0.12) e o
    /// preenchimento segue a escola — neutro, sem cor própria).
    pub fn tema_da_casa() -> Self {
        Self {
            fill: [255, 255, 255, 18],
            border: [255, 255, 255, 31],
        }
    }
}

/// ALPHA-TRIM — a bounding box real dos pixels com alpha > `ALPHA_FLOOR`.
/// `None` quando o buffer é inteiramente transparente (ou vazio/inválido).
pub fn alpha_trim(rgba: &[u8], w: u32, h: u32) -> Option<Trim> {
    if w == 0 || h == 0 || rgba.len() < (w as usize) * (h as usize) * 4 {
        return None;
    }
    let mut t: Option<Trim> = None;
    for y in 0..h {
        let base = (y * w) as usize * 4;
        for x in 0..w {
            if rgba[base + (x as usize) * 4 + 3] > ALPHA_FLOOR {
                t = Some(match t {
                    Some(mut p) => {
                        p.x0 = p.x0.min(x);
                        p.y0 = p.y0.min(y);
                        p.x1 = p.x1.max(x + 1);
                        p.y1 = p.y1.max(y + 1);
                        p
                    }
                    None => Trim {
                        x0: x,
                        y0: y,
                        x1: x + 1,
                        y1: y + 1,
                    },
                });
            }
        }
    }
    t
}

/// A densidade de pixels opacos DENTRO do bbox (pixels com alpha >
/// `ALPHA_FLOOR` / área do bbox). O "H" do Hytale (traço fino, muito
/// vazio entre as pernas) afunda abaixo de 0.45; um ícone cheio flutua
/// em 0.8–1.0.
pub fn opaque_density(rgba: &[u8], w: u32, t: &Trim) -> f32 {
    let area = t.area();
    if area == 0 {
        return 0.0;
    }
    let mut opacos = 0u32;
    for y in t.y0..t.y1 {
        let base = (y * w) as usize * 4;
        for x in t.x0..t.x1 {
            if rgba[base + (x as usize) * 4 + 3] > ALPHA_FLOOR {
                opacos += 1;
            }
        }
    }
    opacos as f32 / area as f32
}

/// A classificação: densidade < 0.45 → o glifo precisa de base squircle.
/// Exatamente 0.45 é ícone cheio (o `<` é fechado do lado do fundo).
pub fn needs_squircle(density: f32) -> bool {
    density < DENSITY_SQUIRCLE
}

/// O funil único: buffer RGBA reto de entrada (largura/altura qualquer)
/// → textura `slot × slot` RGBA8 com o glifo aparado, escalado a 80% do
/// slot, centrado em (slot/2, slot/2) e — se for silhueta — o squircle
/// de fundo já pintado por baixo. Buffer vazio/transparente devolve o
/// slot transparente (nunca pânico: o glifo honesto cobre depois).
pub fn normalize(rgba: &[u8], w: u32, h: u32, slot: u32, style: &SquircleStyle) -> Vec<u8> {
    let mut canvas = vec![0u8; (slot as usize) * (slot as usize) * 4];
    if slot == 0 {
        return canvas;
    }
    let Some(t) = alpha_trim(rgba, w, h) else {
        return canvas;
    };
    let density = opaque_density(rgba, w, &t);
    if needs_squircle(density) {
        draw_squircle(&mut canvas, slot, style);
    }
    // a escala proporcional: o maior eixo do glifo casa com 80% do slot
    let alvo = GLYPH_FILL * slot as f32;
    let maior = t.w().max(t.h()).max(1) as f32;
    let escala = alvo / maior;
    let nw = ((t.w() as f32 * escala).round() as u32).clamp(1, slot);
    let nh = ((t.h() as f32 * escala).round() as u32).clamp(1, slot);
    let dx = (slot - nw) / 2;
    let dy = (slot - nh) / 2;
    blit_bilinear(rgba, w, &t, &mut canvas, slot, dx, dy, nw, nh);
    canvas
}

/// O squircle de fundo: retângulo arredondado cobrindo o slot inteiro
/// (border-radius 22% do lado), preenchimento `style.fill` + a borda
/// interna de 1px `style.border`. A cobertura por pixel vem do SDF do
/// retângulo arredondado com rampa antisserrilhada de 1px.
fn draw_squircle(canvas: &mut [u8], slot: u32, style: &SquircleStyle) {
    let s = slot as f32;
    let r = SQUIRCLE_RADIUS * s;
    // meia-larguras do SDF (centro no meio do slot)
    let hx = s / 2.0 - r;
    let hy = s / 2.0 - r;
    for py in 0..slot {
        for px in 0..slot {
            let cx = px as f32 + 0.5 - s / 2.0;
            let cy = py as f32 + 0.5 - s / 2.0;
            // SDF do retângulo arredondado (negativo = dentro)
            let qx = cx.abs() - hx;
            let qy = cy.abs() - hy;
            let fora = qx.max(0.0).hypot(qy.max(0.0));
            let dentro = qx.max(qy).min(0.0);
            let dist = fora + dentro - r;
            // o preenchimento (rampa de 1px na borda externa)
            let cov = (0.5 - dist).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend_px(canvas, slot, px, py, &style.fill, cov);
            }
            // a borda interna de 1px: a faixa [-1, 0] do SDF
            let anel = (1.0 - (dist + 0.5).abs()).clamp(0.0, 1.0);
            if anel > 0.0 {
                blend_px(canvas, slot, px, py, &style.border, anel);
            }
        }
    }
}

/// O blend "over" de uma cor translúcida (alpha já escalado pela
/// cobertura) sobre o pixel do canvas — straight alpha dos dois lados.
fn blend_px(canvas: &mut [u8], slot: u32, x: u32, y: u32, cor: &[u8; 4], cov: f32) {
    let i = ((y * slot + x) * 4) as usize;
    let a_src = (cor[3] as f32 / 255.0) * cov;
    if a_src <= 0.0 {
        return;
    }
    let a_dst = canvas[i + 3] as f32 / 255.0;
    let a_out = a_src + a_dst * (1.0 - a_src);
    if a_out <= 0.0 {
        return;
    }
    for c in 0..3 {
        let v = (cor[c] as f32 * a_src + canvas[i + c] as f32 * a_dst * (1.0 - a_src)) / a_out;
        canvas[i + c] = v.round().clamp(0.0, 255.0) as u8;
    }
    canvas[i + 3] = (a_out * 255.0).round().clamp(0.0, 255.0) as u8;
}

/// O redimensionamento bilinear do glifo recortado para `nw × nh`,
/// pintado no canvas a partir de `(dx, dy)` — a amostragem é feita em
/// alfa pré-multiplicado (as bordas do glifo não escurecem) e o
/// resultado volta a alfa reto.
/// (v165 — o nove-argumentos é a GRAMÁTICA do blit: fonte, recorte,
/// destino, slot e as DUAS dimensões — o leitor de pixel não paga a
/// taxa de um struct de era por um lint de contagem).
#[allow(clippy::too_many_arguments)]
fn blit_bilinear(
    src: &[u8],
    sw: u32,
    t: &Trim,
    canvas: &mut [u8],
    slot: u32,
    dx: u32,
    dy: u32,
    nw: u32,
    nh: u32,
) {
    // o recorte em f32 pré-multiplicado
    let tw = t.w();
    let th = t.h();
    let mut pm = vec![[0f32; 4]; (tw * th) as usize];
    for y in 0..th {
        for x in 0..tw {
            let si = (((t.y0 + y) * sw + (t.x0 + x)) * 4) as usize;
            let a = src[si + 3] as f32 / 255.0;
            let di = (y * tw + x) as usize;
            pm[di] = [
                src[si] as f32 * a,
                src[si + 1] as f32 * a,
                src[si + 2] as f32 * a,
                a,
            ];
        }
    }
    let amost = |x: u32, y: u32| -> [f32; 4] {
        let x = x.min(tw - 1) as usize;
        let y = y.min(th - 1) as usize;
        pm[y * tw as usize + x]
    };
    for j in 0..nh {
        for i in 0..nw {
            // o centro do pixel de destino em coordenadas do recorte
            let fx = (i as f32 + 0.5) * tw as f32 / nw as f32 - 0.5;
            let fy = (j as f32 + 0.5) * th as f32 / nh as f32 - 0.5;
            let x0 = fx.floor().max(0.0) as u32;
            let y0 = fy.floor().max(0.0) as u32;
            let tx = (fx - x0 as f32).clamp(0.0, 1.0);
            let ty = (fy - y0 as f32).clamp(0.0, 1.0);
            let p00 = amost(x0, y0);
            let p10 = amost(x0 + 1, y0);
            let p01 = amost(x0, y0 + 1);
            let p11 = amost(x0 + 1, y0 + 1);
            let mut px = [0f32; 4];
            for c in 0..4 {
                let top = p00[c] * (1.0 - tx) + p10[c] * tx;
                let bot = p01[c] * (1.0 - tx) + p11[c] * tx;
                px[c] = top * (1.0 - ty) + bot * ty;
            }
            // alfa reto de volta + o blend sobre o canvas (o squircle
            // pode já estar por baixo)
            let a = px[3].clamp(0.0, 1.0);
            if a > 0.0 {
                // v157 — O UN-PREMULTIPLY HONESTO: `pm` carrega 0..255
                // pré-multiplicado (a prova da CI v156 flagrou o `* 255`
                // de era — todo pixel opaco nascia BRANCO [255,255,255]:
                // px[c]/a já devolve 0..255, a segunda escala era o crime)
                let cor = [
                    (px[0] / a).round().clamp(0.0, 255.0) as u8,
                    (px[1] / a).round().clamp(0.0, 255.0) as u8,
                    (px[2] / a).round().clamp(0.0, 255.0) as u8,
                    (a * 255.0).round().clamp(0.0, 255.0) as u8,
                ];
                let cx = dx + i;
                let cy = dy + j;
                if cx < slot && cy < slot {
                    blend_px(canvas, slot, cx, cy, &cor, 1.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um buffer RGBA de ajuda: `quad(x, y, w, h, alpha)` pinta um bloco.
    fn buffer(w: u32, h: u32, quads: &[(u32, u32, u32, u32, u8)]) -> Vec<u8> {
        let mut b = vec![0u8; (w * h * 4) as usize];
        for &(qx, qy, qw, qh, a) in quads {
            for y in qy..(qy + qh).min(h) {
                for x in qx..(qx + qw).min(w) {
                    let i = ((y * w + x) * 4) as usize;
                    b[i] = 200;
                    b[i + 1] = 100;
                    b[i + 2] = 50;
                    b[i + 3] = a;
                }
            }
        }
        b
    }

    #[test]
    fn alpha_trim_acha_a_caixa_real_e_descarta_a_margem() {
        // 10×10 com 3px de margem transparente à esquerda e em cima
        let b = buffer(10, 10, &[(3, 3, 4, 5, 255)]);
        let t = alpha_trim(&b, 10, 10).expect("há pixels opacos");
        assert_eq!(t, Trim { x0: 3, y0: 3, x1: 7, y1: 8 });
        assert_eq!(t.w(), 4);
        assert_eq!(t.h(), 5);
    }

    #[test]
    fn alpha_trim_ignora_o_alfa_no_piso_e_16() {
        // alpha 16 é o piso (NÃO conta); 17 conta
        let b = buffer(4, 4, &[(0, 0, 1, 1, 16), (2, 2, 1, 1, 17)]);
        let t = alpha_trim(&b, 4, 4).expect("o alpha 17 é visível");
        assert_eq!(t, Trim { x0: 2, y0: 2, x1: 3, y1: 3 });
    }

    #[test]
    fn alpha_trim_de_buffer_transparente_e_none() {
        let b = buffer(6, 6, &[]);
        assert!(alpha_trim(&b, 6, 6).is_none());
        assert!(alpha_trim(&b, 0, 0).is_none());
    }

    #[test]
    fn densidade_classifica_a_silhueta_e_o_icone_cheio() {
        // o "H" do Hytale: pernas de 4px + a travessa — muito vazio
        let h_hytale = buffer(
            40,
            40,
            &[(4, 0, 4, 40, 255), (32, 0, 4, 40, 255), (8, 18, 24, 4, 255)],
        );
        let t = alpha_trim(&h_hytale, 40, 40).unwrap();
        let d_silhueta = opaque_density(&h_hytale, 40, &t);
        assert!(d_silhueta < 0.45, "o H é silhueta: {d_silhueta}");
        assert!(needs_squircle(d_silhueta));

        // o ícone cheio (Firefox/Thunar): um bloco sólido
        let cheio = buffer(40, 40, &[(0, 0, 40, 40, 255)]);
        let t2 = alpha_trim(&cheio, 40, 40).unwrap();
        let d_cheio = opaque_density(&cheio, 40, &t2);
        assert!((d_cheio - 1.0).abs() < 1e-6);
        assert!(!needs_squircle(d_cheio));
    }

    #[test]
    fn o_limiar_e_fechado_do_lado_do_fundo() {
        // exatamente 0.45 É ícone cheio (só < 0.45 ganha squircle)
        assert!(!needs_squircle(0.45));
        assert!(needs_squircle(0.4499));
        assert!(!needs_squircle(0.9));
    }

    #[test]
    fn normalize_escala_o_glifo_a_80_por_cento_do_slot_e_centra() {
        // glifo 40×20 num buffer 100×100 → slot 50: maior eixo casa 40px
        // (= 80% de 50) e a caixa nasce centrada em (25, 25)
        let b = buffer(100, 100, &[(30, 40, 40, 20, 255)]);
        let out = normalize(&b, 100, 100, 50, &SquircleStyle::tema_da_casa());
        let t = alpha_trim(&out, 50, 50).expect("o glifo está no canvas");
        assert_eq!(t.w(), 40, "80% do slot 50");
        assert_eq!(t.h(), 20, "proporcional (2:1)");
        assert_eq!(t.x0, 5, "centrado em w/2");
        assert_eq!(t.x1, 45);
        assert_eq!(t.y0, 15, "centrado em h/2");
        assert_eq!(t.y1, 35);
        // e o pixel central é o do glifo (não o fundo)
        let c = ((25 * 50 + 25) * 4) as usize;
        assert_eq!(out[c + 3], 255);
        assert_eq!(out[c], 200);
    }

    #[test]
    fn normalize_pinta_o_squircle_sob_a_silhueta_e_nao_sob_o_cheio() {
        let estilo = SquircleStyle::tema_da_casa();
        // silhueta "H" → o canto externo do slot é transparente (o
        // raio de 22% corta o canto) e a aresta central tem a borda 1px
        let h = buffer(40, 40, &[(4, 0, 4, 40, 255), (32, 0, 4, 40, 255), (8, 18, 24, 4, 255)]);
        let out = normalize(&h, 40, 40, 40, &estilo);
        let (lado, bytes_por_pixel) = (40usize, 4usize);
        let canto = (lado + 1) * bytes_por_pixel;
        assert_eq!(out[canto + 3], 0, "o canto do squircle é transparente");
        let borda_meio = 20 * bytes_por_pixel; // aresta superior, centro
        assert!(out[borda_meio + 3] > 0, "a borda interna de 1px existe");
        // o centro do slot (vazio do "H": entre as pernas, fora da
        // travessa) carrega o PREENCHIMENTO do squircle
        let centro = (5 * lado + 20) * bytes_por_pixel;
        assert!(out[centro + 3] > 0, "o preenchimento neutro existe");
        assert!(out[centro + 3] < 255, "e é translúcido");

        // ícone cheio → SEM fundo extra: fora do glifo é transparente
        let cheio = buffer(40, 40, &[(5, 5, 30, 30, 255)]);
        let out2 = normalize(&cheio, 40, 40, 40, &estilo);
        let fora = (lado + 20) * bytes_por_pixel;
        assert_eq!(out2[fora + 3], 0, "ícone cheio não ganha base");
    }

    #[test]
    fn normalize_de_buffer_vazio_devolve_slot_transparente() {
        let b = buffer(8, 8, &[]);
        let out = normalize(&b, 8, 8, 8, &SquircleStyle::tema_da_casa());
        assert_eq!(out.len(), 8 * 8 * 4);
        assert!(out.iter().all(|&v| v == 0));
    }

    #[test]
    fn normalize_preserva_as_cores_do_glifo_sobre_a_base() {
        // o pixel opaco do glifo por cima do preenchimento fica com a
        // COR do glifo (o blend "over" respeita os 255 de alfa)
        let h = buffer(40, 40, &[(4, 0, 4, 40, 255), (32, 0, 4, 40, 255), (8, 18, 24, 4, 255)]);
        let out = normalize(&h, 40, 40, 40, &SquircleStyle::tema_da_casa());
        // a perna esquerda do H no CANVAS de destino (o glifo 80% pousa em
        // dx=7 — a coluna 6 de era era o SQUIRCLE, não o glifo: a prova da
        // CI flagrou o pixel fora da caixa; 8-9 é o miolo da perna)
        let px = ((20 * 40 + 8) * 4) as usize;
        assert_eq!(out[px + 3], 255);
        assert_eq!(out[px], 200);
        assert_eq!(out[px + 1], 100);
        assert_eq!(out[px + 2], 50);
    }
}

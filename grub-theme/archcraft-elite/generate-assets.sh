#!/usr/bin/env bash
# ═══════════════════════════════════════════════════════════════════════════
# Archcraft ELITE · generate-assets.sh (v160 — A RECEITA VERSIONADA, na
# linguagem da casa)
# ─────────────────────────────────══────────────────────────────────────────
# O theme.txt cita ESTA receita ("tudo gerado pelo generate-assets — a
# receita versionada junto com os binários") desde a F33: ela nasceu na
# v159 com o redesign das proporções e veste a SIMETRIA MATEMÁTICA na
# v160 — e em BASH+GAWK, porque A LEI DA CASA É ZERO PYTHON no index
# (a erradicação 1.0-103: o juiz é o craft-audit de casa; a primeira
# tentativa desta receita em python foi flagrada pela própria porteira
# e renasceu na linguagem da casa).
#
# A LEI DA SIMETRIA (v160 — a cura da borrada de v159): ESPESSURA DA
# BORDA == TAMANHO DO CANTO == raio+1, anel de 1 px em TUDO. O gui_box.c
# desenha o c a partir de x+largura(w) e y+altura(n) — quando o CANTO é
# MAIOR que a borda que divide a fileira com ele (v159: canto 7×7 contra
# n/s de 4 px na seleção, canto 4×4 contra n/s de 1 px na barra), o c
# ESTICA por cima do arco do canto e o anel derrete na emenda; com a
# lei, o c assenta EXATAMENTE depois do canto e o anel fecha REDONDO
# nas diagonais E contínuo nas retas — zero esticão na espessura.
#
#   · FAMÍLIA A — AS CAIXAS (selection_* e menu_box_*): cantos 6×6
#     (raio 5), n/s 48×6, e/w 6×32, c 32×32. A seleção veste o vidro
#     #242436 translúcido (alpha 232) com o anel #a855f7 — a voz do
#     acento; o menu_box (o container do cardápio e o terminal-box,
#     antes fósseis 24×24 de era FORA da receita) entra na família com
#     o MESMO vidro e o anel #585b70 do trilho — a hierarquia fala: o
#     container sussurra (a família do CHROME), a seleção é a única
#     voz alta do cardápio;
#   · FAMÍLIA B — AS BARRAS de 8 px de ALTURA TOTAL (progress_bar_* e
#     progress_highlight_*): cantos 3×3 (raio 2), n/s 48×3, e/w 3×8,
#     c 32×2 — a PILHA NATIVA 3+2+3 = 8 casa o height=8 do theme.txt
#     SEM esticão vertical nenhum; o trilho #242436 com borda #585b70;
#     o preenchimento #a855f7 com borda #cba6f7;
#   · item_*.png — os de era seguem intocados (24×24, a receita NÃO os
#     regenera; a auditoria viva da fase 10 os cobra consumidos, não
#     refeitos).
#
# A GRAMÁTICA DO 9-SLICE DO GRUB (gui_box.c): os CANTOS são desenhados no
# tamanho deles (a espessura da moldura do box é a dimensão do canto); as
# bordas n/s esticam NA HORIZONTAL e casam a altura do canto; e/w esticam
# na vertical. O arredondado mora nos cantos, as linhas retas nas bordas,
# o vidro translúcido no centro — e a LEI acima garante que os três se
# encontram SEM costura.
#
# O PNG nasce de ferramentas de sempre: o GAWK faz a matemática (o SDF dos
# cantos, Adler-32 e CRC-32 com os builtins and()/xor(), os blocos deflate
# ARMAZENADOS — compressão zero, determinismo total) e emite as sequências
# \xNN; o printf %b do bash escreve os bytes (um builtin por arquivo, zero
# forks no caminho quente). Rodar de novo devolve OS MESMOS BYTES.
#
# Executar:  bash grub-theme/archcraft-elite/generate-assets.sh
# ═══════════════════════════════════════════════════════════════════════════
set -euo pipefail
AQUI="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# ── O MOTOR GAWK (uma passada por fatia; params por -v; sai em \xNN) ────────
# kind: c = centro · b = borda reta (lado) · k = canto SDF (canto, raio)
# paleta: fr/fg/fb = preenchimento · br/bg/bb = borda · alpha = alpha do
# preenchimento (a borda é sempre opaca); o pixel casa r,g,b,a
MOTOR=$(cat <<'MOTORAWK'
BEGIN {
    SIGN[0] = 137; SIGN[1] = 80; SIGN[2] = 78; SIGN[3] = 71
    SIGN[4] = 13;  SIGN[5] = 10; SIGN[6] = 26; SIGN[7] = 10
    TAGS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    IHDR_FIXO[0] = 8; IHDR_FIXO[1] = 6; IHDR_FIXO[2] = 0
    IHDR_FIXO[3] = 0; IHDR_FIXO[4] = 0
    EXP256[0] = 16777216; EXP256[1] = 65536; EXP256[2] = 256; EXP256[3] = 1
    # os bytes vivem em vals[] (VALORES — nunca strings com NUL: o awk
    # escreve direto no arquivo com %c sob LC_ALL=C; a substituição de
    # comando do bash COME NUL e nunca entrou no caminho)
    for (y = 0; y < alt; y++) {
        wraw(0)                                   # o filtro 0 da linha
        for (x = 0; x < larg; x++) {
            pixel(x, y)
            wraw(r); wraw(g); wraw(b); wraw(a)
        }
    }
    # a stream zlib: 0x78 0x01 + blocos ARMAZENADOS (≤65535) + adler32
    zlen = 0
    wzb(120); wzb(1)   # 0x78 0x01 em DECIMAL (o mawk não fala hex)
    p = 0
    while (p < n) {
        bloco = n - p; if (bloco > 65535) bloco = 65535
        wzb((p + bloco >= n) ? 1 : 0)
        wzb(bloco % 256); wzb(int(bloco / 256) % 256)
        wzb(xor_(bloco % 256, 255)); wzb(xor_(int(bloco / 256) % 256, 255))
        for (i = 0; i < bloco; i++) wzb(raw[p + i])
        p += bloco
    }
    # adler-32 do stream de pixels (big-endian)
    A = 1; B = 0
    for (i = 0; i < n; i++) { A = (A + raw[i]) % 65521; B = (B + A) % 65521 }
    wzb(int(B / 256) % 256); wzb(B % 256); wzb(int(A / 256) % 256); wzb(A % 256)   # adler32 = B:16bits || A:16bits (big-endian)
    # ── O PNG NA TELA (stdout → o arquivo do bash) ──
    for (i = 0; i < 8; i++) wb(SIGN[i])
    chunk("IHDR")
    chunk("IDAT")
    chunk("IEND")
}
function pixel(x, y) {
    if (kind == "c") { r = fr; g = fg; b = fb; a = alfa; return }
    if (kind == "b") {
        linha = (lado == "n" && y == 0) || (lado == "s" && y == alt - 1) \
             || (lado == "w" && x == 0) || (lado == "e" && x == larg - 1)
        if (linha) { r = br; g = bg; b = bb; a = 255 } else { r = fr; g = fg; b = fb; a = alfa }
        return
    }
    # o canto SDF: a fatia [0,l)×[0,a) de uma caixa virtual 2l×2a — o
    # pedaço deste canto deslocado ao canto dele (o arco mora AQUI)
    vx = x; if (canto ~ /e/) vx += larg
    vy = y; if (canto ~ /s/) vy += alt
    d = sdf(vx, vy, 2 * larg, 2 * alt, raio)
    if (d > 0.5)       { a = 0 }
    else if (d > -0.5) { r = br; g = bg; b = bb; a = 255 }
    else               { r = fr; g = fg; b = fb; a = alfa }
}
function sdf(x, y, l, a, rr,     cx, cy, qx, qy, nx, ny) {
    # a distância assinada ao retângulo arredondado (o anel uniforme)
    cx = (l - 1) / 2.0; cy = (a - 1) / 2.0
    qx = x - cx; if (qx < 0) qx = -qx; qx = qx - (l - 1) / 2.0 + rr
    qy = y - cy; if (qy < 0) qy = -qy; qy = qy - (a - 1) / 2.0 + rr
    nx = (qx > 0) ? qx : 0; ny = (qy > 0) ? qy : 0
    return sqrt(nx * nx + ny * ny) - rr
}
# ── os acúmulos: raw = pixels (base do adler); z = a stream zlib ──
function wraw(v) { raw[n++] = v }
function wzb(v)  { zz[zlen++] = v }
# ── a escrita de UM byte (mawk/gawk sob LC_ALL=C: %c numérico = o byte) ──
function wb(v)   { printf("%c", v) }
function u32w(v) { wb(int(v / 16777216) % 256); wb(int(v / 65536) % 256); wb(int(v / 256) % 256); wb(v % 256) }
# ── o chunk: length + tag + corpo + crc32(tag+corpo) — o corpo entra em
#    vals[] (base ibase..ibase+ilen-1); o crc corre sobre TAG+corpo
function chunk(tag,     i, b, corpoLen, c) {
    # o corpo do chunk é a stream z (IDAT) ou o IHDR fixo
    if (tag == "IHDR") { corpoLen = 13; }
    else if (tag == "IDAT") { corpoLen = zlen }
    else { corpoLen = 0 }
    total = 4 + corpoLen                       # tag + corpo no crc
    u32w(corpoLen)
    c = 4294967295
    # os 4 bytes do tag (ASCII) alimentam o crc E a saída
    for (i = 1; i <= 4; i++) {
        b = index(TAGS, substr(tag, i, 1))
        b = (b - 1) % 26 + 65                  # A=65 (os tags são A-Z maiúsculo)
        wb(b)
        c = crcbyte(c, b)
    }
    for (i = 0; i < corpoLen; i++) {
        if (tag == "IHDR") b = ihdr_byte(i)
        else b = zz[i]
        wb(b)
        c = crcbyte(c, b)
    }
    u32w(xor_(c, 4294967295))
}
function ihdr_byte(i) {
    # w(4) h(4) 08 06 00 00 00
    if (i < 4) return int(larg / EXP256[i]) % 256
    if (i < 8) return int(alt / EXP256[i - 4]) % 256
    return IHDR_FIXO[i - 8]
}
function crcbyte(c, b,     i, j, k) {
    if (!TBLPRONTA) {
        for (i = 0; i < 256; i++) {
            k = i
            for (j = 0; j < 8; j++) k = (k % 2) ? xor_(3988292384, int(k / 2)) : int(k / 2)
            TBL[i] = k
        }
        TBLPRONTA = 1
    }
    return xor_(TBL[xor_(c % 256, b)], int(c / 256))
}
# o xor em ARITMÉTICA PURA (o mawk do chão não carrega os builtins do
# gawk — a receita é portátil de fábrica)
function xor_(a, b,     rr, bit, va, vb) {
    rr = 0; bit = 1
    while (a > 0 || b > 0) {
        va = a % 2; vb = b % 2
        if (va != vb) rr += bit
        bit *= 2; a = int(a / 2); b = int(b / 2)
    }
    return rr
}
MOTORAWK
)

# ── A PALETA (os tokens da casa) ────────────────────────────────────────────
ROXO_R=168;   ROXO_G=85;   ROXO_B=247     # #a855f7 — o acento
MAUVE_R=203;  MAUVE_G=166; MAUVE_B=247    # #cba6f7 — o acento suave
VIDRO_R=36;   VIDRO_G=36;  VIDRO_B=54     # #242436 — o escuro translúcido
TRILHO_R=88;  TRILHO_G=91; TRILHO_B=112   # #585b70 — a borda do trilho E do container (o chrome)
ALPHA_VIDRO=232

gera() { # gera <arquivo> <kind> <larg> <alt> <lado-ou-canto> <raio> <fr> <fg> <fb> <br> <bg> <bb> <alfa>
    local arq="$1"
    # LC_ALL=C: o %c numérico do awk é o BYTE (em UTF-8 o gawk encodaria
    # código de caractere — o C é a lei do byte cru); a saída vai DIRETO
    # no arquivo (a substituição de comando do bash COME NUL)
    LC_ALL=C awk -v kind="$2" -v larg="$3" -v alt="$4" -v lado="$5" -v canto="$5" \
        -v raio="$6" -v fr="$7" -v fg="$8" -v fb="$9" -v br="${10}" -v bg="${11}" \
        -v bb="${12}" -v alfa="${13}" "$MOTOR" >"$arq"
}

echo "generate-assets v160 (bash+gawk — a receita na linguagem da casa)"

# A FAMÍLIA A — AS CAIXAS (a LEI DA SIMETRIA: cantos 6×6 de raio 5,
# bordas da ESPESSURA DO CANTO — n/s 48×6, e/w 6×32 —, o c 32×32; o
# anel de 1 px fecha contínuo das retas aos arcos, SEM esticão)
gera_caixa() { # gera_caixa <prefixo> <fr> <fg> <fb> <br> <bg> <bb> <alfa>
    local pfx="$1" t l a kind r
    for t in c n s e w ne nw se sw; do
        case "$t" in
            c)   l=32; a=32; kind=c; r=0 ;;
            n|s) l=48; a=6;  kind=b; r=0 ;;
            e|w) l=6;  a=32; kind=b; r=0 ;;
            *)   l=6;  a=6;  kind=k; r=5 ;;
        esac
        gera "$AQUI/${pfx}_${t}.png" "$kind" "$l" "$a" "$t" "$r" \
            "$2" "$3" "$4" "$5" "$6" "$7" "$8"
        printf '  %-28s %s×%s\n' "${pfx}_${t}.png" "$l" "$a"
    done
}
# a SELEÇÃO — o vidro da casa com o anel do acento (a voz que escolhe)
gera_caixa selection "$VIDRO_R" "$VIDRO_G" "$VIDRO_B" "$ROXO_R" "$ROXO_G" "$ROXO_B" "$ALPHA_VIDRO"
# o MENU_BOX — o container do cardápio e o terminal-box entra na
# receita (o fóssil 24×24 de era morre): o MESMO vidro com o anel do
# trilho #585b70 — o CHROME: o container sussurra para a seleção do
# acento ser a única voz alta do cardápio
gera_caixa menu_box "$VIDRO_R" "$VIDRO_G" "$VIDRO_B" "$TRILHO_R" "$TRILHO_G" "$TRILHO_B" "$ALPHA_VIDRO"

# A FAMÍLIA B — AS BARRAS de 8 px de altura total (cantos 3×3 raio 2,
# n/s 48×3, e/w 3×8, o c 32×2 — a PILHA NATIVA 3+2+3 = 8 casa o
# height=8 do papel sem esticão vertical; bordas de 1 px — o trilho
# escuro e o preenchimento do acento)
gera_barra() { # gera_barra <prefixo> <fr> <fg> <fb> <br> <bg> <bb>
    local pfx="$1" t l a kind
    for t in c n s e w ne nw se sw; do
        case "$t" in
            c)   l=32; a=2; kind=c ;;
            n|s) l=48; a=3; kind=b ;;
            e|w) l=3;  a=8; kind=b ;;
            *)   l=3;  a=3; kind=k ;;
        esac
        gera "$AQUI/${pfx}_${t}.png" "$kind" "$l" "$a" "$t" 2 "$2" "$3" "$4" "$5" "$6" "$7" 255
        printf '  %-28s %s×%s\n' "${pfx}_${t}.png" "$l" "$a"
    done
}
gera_barra progress_bar        "$VIDRO_R" "$VIDRO_G" "$VIDRO_B" "$TRILHO_R" "$TRILHO_G" "$TRILHO_B"
gera_barra progress_highlight  "$ROXO_R" "$ROXO_G" "$ROXO_B" "$MAUVE_R" "$MAUVE_G" "$MAUVE_B"

echo "36 fatias regeneradas (a receita é a fonte)"

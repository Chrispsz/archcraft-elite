#!/usr/bin/env python3
# ═══════════════════════════════════════════════════════════════════════════
# Archcraft ELITE · generate-assets.py (v159 — A RECEITA VERSIONADA)
# ────────────────────────────────────────────────────────────────────────────
# O theme.txt cita ESTE arquivo desde a F33 ("tudo gerado pelo
# generate-assets.py — a receita versionada junto com os binários") mas a
# receita NUNCA existiu no repo (a Fase 0 da v159 nomeou a promessa
# faltante). Ela nasce com o redesign das proporções da v159:
#
#   · selection_*.png — o 9-slice da seleção: canto arredondado discreto
#     (6 px de raio, fatias de 7×7), bordas superior/inferior FINAS (os
#     n/s de 4 px de altura — o gfxmenu estica a borda até a espessura do
#     canto), preenchimento escuro translúcido #242436 e borda roxa fina
#     de 1 px #a855f7;
#   · progress_bar_*.png / progress_highlight_*.png — a barra limpa de
#     8 px de ALTURA TOTAL (cantos 4×4, raio 2) com borda de 1 px: o
#     trilho #242436 com borda #585b70; o preenchimento #a855f7 com
#     borda #cba6f7;
#   · item_*.png / menu_box_*.png — os de era seguem intocados (24×24,
#     a receita NÃO os regenera; a auditoria viva da fase 10 os cobra
#     consumidos, não refeitos).
#
# A GRAMÁTICA DO 9-SLICE DO GRUB (gui_box.c): os CANTOS são desenhados no
# tamanho deles (a espessura da moldura do box é a dimensão do canto); as
# bordas n/s esticam NA HORIZONTAL e casam a altura do canto; e/w esticam
# na vertical. A receita desenha cada fatia com a sua máscara — o arredo
# mora nos cantos, as linhas retas nas bordas, o vidro no centro.
#
# ZERO dependência: o PNG nasce de stdlib pura (zlib + struct — o encoder
# mínimo de RGBA 8-bit); rodar de novo devolve OS MESMOS BYTES (a receita
# é determinística — sem Pillow, sem rede, sem surpresa de versão de
# biblioteca).  Executar:  python3 grub-theme/archcraft-elite/generate-assets.py
# ═══════════════════════════════════════════════════════════════════════════
import os
import struct
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))

# A paleta da casa (os MESMOS tokens do theme.css e do theme.txt)
ROXO = (0xA8, 0x55, 0xF7)          # acento primário purple-500
MAUVE = (0xCB, 0xA6, 0xF7)         # acento suave
SELECAO = (0x24, 0x24, 0x36)       # o escuro translúcido da seleção
TRILHO_BORDA = (0x58, 0x5B, 0x70)  # a borda do trilho (surface2)

ALPHA_FILL = 232                   # o translúcido do preenchimento
ALPHA_BORDA = 255                  # a borda é opaca
TRANSPARENTE = (0, 0, 0, 0)


def png_rgba(path, largura, altura, pixel):
    """O encoder PNG mínimo: RGBA 8-bit, sem interlace, filtro 0 por linha.

    pixel(x, y) -> (r, g, b, a) — a receita inteira mora na closure.
    Determinístico por construção: mesmos pixels, mesmos bytes.
    """
    linhas = bytearray()
    for y in range(altura):
        linhas.append(0)  # filtro None
        for x in range(largura):
            linhas.extend(pixel(x, y))

    def chunk(tag, dados):
        bloco = struct.pack(">I", len(dados)) + tag + dados
        return bloco + struct.pack(">I", zlib.crc32(tag + dados) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", largura, altura, 8, 6, 0, 0, 0)
    corpo = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(linhas), 9))
        + chunk(b"IEND", b"")
    )
    with open(path, "wb") as fh:
        fh.write(corpo)


def sdf_caixa(x, y, l, a, raio):
    """A DISTÂNCIA ASSINADA ao retângulo arredondado (SDF clássico):
    negativo = dentro; zero = a borda; positivo = fora. O anel de 1 px
    da borda é |sdf| ≤ 1 — uniforme nas retas E nas diagonais (o shrink
    ingênuo de raio deixava o arco SEM contorno)."""
    cx, cy = (l - 1) / 2.0, (a - 1) / 2.0
    qx = abs(x - cx) - (l - 1) / 2.0 + raio
    qy = abs(y - cy) - (a - 1) / 2.0 + raio
    nx, ny = max(qx, 0.0), max(qy, 0.0)
    return (nx * nx + ny * ny) ** 0.5 - raio


def fatia_canto(l, a, canto, raio):
    """O QUARTO da caixa arredondada (nw/ne/sw/se): o pedaço [0,l)×[0,a)
    de uma caixa virtual posicionada conforme o canto — o arco mora AQUI."""
    pos = {
        "nw": (0, 0), "ne": (1, 0), "sw": (0, 1), "se": (1, 1),
    }[canto]

    def pixel(x, y):
        # as coordenadas na caixa virtual completa (2l × 2a, com o pedaço
        # deste canto deslocado ao canto dele)
        vx = x if pos[0] == 0 else x + l
        vy = y if pos[1] == 0 else y + a
        vl, va = 2 * l, 2 * a
        d = sdf_caixa(vx, vy, vl, va, raio)
        if d > 0.5:
            return TRANSPARENTE
        if d > -0.5:
            return (*ROXO, ALPHA_BORDA)  # o anel de 1 px (o SDF é o juiz)
        return (*SELECAO, ALPHA_FILL)

    return pixel


def fatia_borda(l, a, lado):
    """A BORDA RETA (n/s/e/w): a linha de 1 px no lado de FORA e o vidro
    translúcido no resto (o gfxmenu estica a fatia até a espessura do
    canto — a linha continua linha)."""
    def pixel(x, y):
        borda = {
            "n": y == 0,
            "s": y == a - 1,
            "w": x == 0,
            "e": x == l - 1,
        }[lado]
        if borda:
            return (*ROXO, ALPHA_BORDA)
        return (*SELECAO, ALPHA_FILL)

    return pixel


def fatia_centro(fill=SELECAO, alpha=ALPHA_FILL):
    def pixel(x, y):
        return (*fill, alpha)

    return pixel


def fatia_canto_barra(l, a, canto, raio, fill, borda):
    """O canto da BARRA (trilho/preenchimento): o mesmo arredondado da
    seleção com a paleta da barra."""
    pos = {
        "nw": (0, 0), "ne": (1, 0), "sw": (0, 1), "se": (1, 1),
    }[canto]

    def pixel(x, y):
        vx = x if pos[0] == 0 else x + l
        vy = y if pos[1] == 0 else y + a
        vl, va = 2 * l, 2 * a
        d = sdf_caixa(vx, vy, vl, va, raio)
        if d > 0.5:
            return TRANSPARENTE
        if d > -0.5:
            return (*borda, ALPHA_BORDA)  # o anel de 1 px (o SDF é o juiz)
        return (*fill, ALPHA_BORDA)

    return pixel


def fatia_borda_barra(l, a, lado, fill, borda):
    def pixel(x, y):
        e_borda = {
            "n": y == 0,
            "s": y == a - 1,
            "w": x == 0,
            "e": x == l - 1,
        }[lado]
        if e_borda:
            return (*borda, ALPHA_BORDA)
        return (*fill, ALPHA_BORDA)

    return pixel


def main():
    gerados = []

    # A SELEÇÃO (v159): cantos 7×7 (o raio de 6 + a borda de 1), as bordas
    # n/s de 4 px de altura (FINAS — o gfxmenu estica ao canto), e/w de 7
    # (a espessura do canto), o centro 32×32 de vidro translúcido
    esp = 7  # a espessura da moldura (a dimensão do canto)
    fatias = [("c", 32, 32)]
    fatias += [("n", 48, 4), ("s", 48, 4)]
    fatias += [("e", esp, 32), ("w", esp, 32)]
    fatias += [("ne", esp, esp), ("nw", esp, esp), ("se", esp, esp), ("sw", esp, esp)]
    for tipo, l, a in fatias:
        caminho = os.path.join(HERE, f"selection_{tipo}.png")
        if tipo == "c":
            pixel = fatia_centro()
        elif tipo in ("n", "s", "e", "w"):
            pixel = fatia_borda(l, a, tipo)
        else:
            pixel = fatia_canto(l, a, tipo, raio=6)
        png_rgba(caminho, l, a, pixel)
        gerados.append((caminho, l, a))

    # A BARRA (v159): 8 px de ALTURA TOTAL nos cantos 4×4 (raio 2); as
    # bordas de 1 px; o trilho escuro e o preenchimento roxo
    for prefixo, fill, borda in [
        ("progress_bar", SELECAO, TRILHO_BORDA),
        ("progress_highlight", ROXO, MAUVE),
    ]:
        fatias = [("c", 32, 6)]
        fatias += [("n", 48, 1), ("s", 48, 1)]
        fatias += [("e", 1, 6), ("w", 1, 6)]
        fatias += [("ne", 4, 4), ("nw", 4, 4), ("se", 4, 4), ("sw", 4, 4)]
        for tipo, l, a in fatias:
            caminho = os.path.join(HERE, f"{prefixo}_{tipo}.png")
            if tipo == "c":
                pixel = fatia_centro(fill, ALPHA_BORDA)
            elif tipo in ("n", "s", "e", "w"):
                pixel = fatia_borda_barra(l, a, tipo, fill, borda)
            else:
                pixel = fatia_canto_barra(l, a, tipo, raio=2, fill=fill, borda=borda)
            png_rgba(caminho, l, a, pixel)
            gerados.append((caminho, l, a))

    for caminho, l, a in gerados:
        print(f"  {os.path.basename(caminho):28s} {l}×{a}")
    print(f"generate-assets v159: {len(gerados)} fatias regeneradas (a receita é a fonte)")


if __name__ == "__main__":
    main()

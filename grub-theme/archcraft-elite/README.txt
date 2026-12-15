# Archcraft ELITE · GRUB2 theme — O TEMA DO BOOT DA CASA (F33 · 1.0-153)
# ──────────────────────────────────────────────────────────────────────────────
# A paleta Obsidiana da casa no primeiro frame da máquina: os MESMOS
# tokens do theme.css das barras (base #11111b, seleção #1e1e2e, acento
# #a855f7, acento forte #cba6f7, texto #cdd6f4, mudo #6c7086) — o boot
# fala a língua visual do desktop.
#
# OS ASSETS (auto-contidos, a fonte de verdade é o binário):
#   · background.png — 960x540 (escala no boot): a mesa obsidiana com
#     o véu vertical (luz +6 que sobe do chão), a AURORA do acento (o
#     halo 26,20,40 com blur 48 atrás do menu) e o filete #cba6f7 de
#     2px na base.
#   · menu_box_*.png — o 9-slice do container (o cardápio e o
#     terminal-box): o MESMO vidro #242436 translúcido da seleção com o
#     anel #585b70 do trilho (o CHROME — o container sussurra para a
#     seleção do acento ser a única voz alta); fatias da FAMÍLIA A
#     (v160: cantos 6×6 raio 5, n/s 48×6, e/w 6×32, c 32×32 — o fóssil
#     24×24 de era morreu).
#   · selection_*.png — o 9-slice da linha selecionada: o vidro #242436
#     translúcido (alpha 232) com o anel #a855f7 de 1 px (cantos 6×6
#     raio 5 — a FAMÍLIA A da lei da simetria).
#   · item_*.png — o repouso TRANSPARENTE (o texto puro respira; a
#     seleção é a única voz; tiles 24×24 de era — a receita não é deles).
#   · progress_bar_*.png / progress_highlight_*.png — a contagem
#     regressiva na FAMÍLIA B de 8 px de altura total: cantos 3×3 raio
#     2, n/s 48×3, e/w 3×8, c 32×2 (a PILHA NATIVA 3+2+3 = 8 casa o
#     height=8 do theme.txt sem esticão); o trilho #242436 com borda
#     #585b70, o realce #a855f7 com borda #cba6f7.
#   · icons/*.png — os ícones de classe 96x96 (o GRUB escala ao boot):
#     tile #1e1e2e com borda #cba6f7 e o glifo #a855f7 (arch=triângulo,
#     gnu-linux/linux=cursor de comando, windows=quatro vidros,
#     macosx=a fruta, memdisk=disquete, uefi/base/helper=os mesmos).
#
# A RECEITA DE GERAÇÃO dos PNGs mora AO LADO, no generate-assets.sh
# (bash+gawk — a linguagem da casa, ZERO python; determinística: rodar
# de novo devolve os mesmos bytes). v160: a receita e ESTE papel são
# DOCUMENTAÇÃO do repo — NUNCA embarcam no pacote (o staging do build
# filtra: só os PNGs da raiz, o theme.txt, os icons/ e o fonts/ vazio
# viajam; os .pf2 nascem no chão de cada máquina via grub-mkfont).
#
# AS FONTES: NÃO viajam binárias no repo — o elite-grub-theme gera o
# .pf2 legível via grub-mkfont no chão de cada máquina (veja o
# fonts/README.txt).

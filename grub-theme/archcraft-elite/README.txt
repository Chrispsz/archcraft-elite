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
#   · menu_box_*.png — o 9-slice do container: vidro rgba(17,17,27,0.95)
#     com borda #cba6f7 (2px, raio 10); fatias de 24px.
#   · selection_*.png — o 9-slice da linha selecionada: #1e1e2e com a
#     borda #a855f7 (raio 8).
#   · item_*.png — o repouso TRANSPARENTE (o texto puro respira; a
#     seleção é a única voz).
#   · progress_bar_*.png / progress_highlight_*.png — a contagem
#     regressiva: trilho #1e1e2e com contorno #6c7086, realce #a855f7
#     (fatias RETAS de 8px — o canto arredondado não sobrevive ao
#     esticão do 9-slice numa régua fina).
#   · icons/*.png — os ícones de classe 96x96 (o GRUB escala ao boot):
#     tile #1e1e2e com borda #cba6f7 e o glifo #a855f7 (arch=triângulo,
#     gnu-linux/linux=cursor de comando, windows=quatro vidros,
#     macosx=a fruta, memdisk=disquete, uefi/base/helper=os mesmos).
#
# A RECEITA DE GERAÇÃO dos PNGs mora na HISTÓRIA do repo (a lei da casa
# é ZERO .py no index — o gate do Calamares morreu e não volta): os
# binários são mantidos AQUI como a fonte de verdade; a paleta e a
# geometria acima documentam cada decisão para a regeneração manual.
#
# AS FONTES: NÃO viajam binárias no repo — o elite-grub-theme gera o
# .pf2 legível via grub-mkfont no chão de cada máquina (veja o
# fonts/README.txt).

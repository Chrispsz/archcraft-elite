# Archcraft ELITE · GRUB2 theme — AS FONTES (F33 · 1.0-153)
# ──────────────────────────────────────────────────────────────────────────────
# O tema NÃO carrega binário de fonte no repo: o .pf2 LEGÍVEL nasce na
# INSTALAÇÃO via grub-mkfont (a regra da frente 33: o tema é auto-contido
# nos ASSETS de imagem; a fonte é GERADA no chão de cada máquina — a
# família da casa em primeiro lugar, a escada de sistema atrás). O
# gerador que veste as fontes mora NO elite-post-upgrade (a função
# elite_grub_tema), no hook da transação e no elite-install-stage — TODOS
# seguem a MESMA receita:
#
#   1. A ESCADA DE TTF (a família da casa de primeira):
#        JetBrainsMono NF (archcraft-fonts) -> DejaVu Sans -> DejaVu Sans
#        Mono -> Noto Sans -> o primeiro *.ttf de /usr/share/fonts.
#   2. O grub-mkfont gera fonts/Elite-12.pf2 e fonts/Elite-16.pf2 (e o
#      Elite-20 do título) DENTRO do diretório do tema instalado.
#   3. O NOME de família REAL lido da seção NAME do pf2 (formato PFF2:
#      "Família Estilo Tamanho") REESCREVE as linhas "font" do theme.txt
#      — o papel nunca carrega um nome que o seu pf2 não tem.
#   4. SEM grub-mkfont no chão: o unicode.pf2 do PRÓPRIO pacote do grub
#      (/usr/share/grub/unicode.pf2) veste os três lugares (a escada
#      nunca fica sem degrau — o tema nunca morre por falta de fonte).
#
# O generate-assets.sh (no diretório raiz do tema) é a RECEITA versionada
# dos PNGs; ESTE arquivo é a RECEITA das fontes. Os binários de fonte NÃO
# viajam no git. v160: ESTE papel é DOCUMENTAÇÃO do repo — NUNCA embarca
# no pacote (o fonts/ do pacote nasce VAZIO no staging; os .pf2 são
# filhos do chão de cada máquina).

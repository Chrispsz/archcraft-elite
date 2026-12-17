#!/usr/bin/env bash
# (shebang pro shellcheck; ao ser anexado ao customize_airootfs.sh isto vira
#  apenas um comentário no meio do arquivo — sem efeito em runtime)
# shellcheck shell=bash disable=SC2016
#
# ════════════════════════════════════════════════════════════════════
# ── ELITE v2 ─────────────────────────────────────────────────────────
#  Roda DENTRO do airootfs no fim do customize_airootfs.sh do Archcraft
#  (fase de BUILD). Prepara o CachyOS p/ a sessão live E p/ o sistema
#  instalado (o Calamares/unpackfs copia este root inteiro p/ o disco),
#  e faz a cirurgia no Calamares p/ o kernel BORE também bootar no
#  sistema instalado (unpackfs + initcpio@elite).
# ════════════════════════════════════════════════════════════════════

ELITE_KEY="F3B607488DB35A47"
ELITE_MIRROR="https://us.cachyos.org"
ELITE_MIRROR2="https://cdn77.cachyos.org"
ELITE_KEYRING_PINNED="cachyos-keyring-20240331-1-any.pkg.tar.zst"
ELITE_V3ML_PINNED="cachyos-v3-mirrorlist-27-1-any.pkg.tar.zst"

## [E0] DNS no chroot (o fallback de rede do E2 usa curl; o arch-chroot
##      normalmente copia o resolv.conf, mas o symlink stub do
##      systemd-resolved pode estar morto)
if [[ ! -e /etc/resolv.conf ]]; then
    rm -f /etc/resolv.conf
    printf 'nameserver 1.1.1.1\nnameserver 8.8.8.8\n' > /etc/resolv.conf
fi

## [E1] chave CachyOS no keyring do chroot (fix #20: o chroot vem SEM gnupg —
##      pacstrap -G não copia o do host e nada o inicializa; sem isto,
##      recv/lsign morrem com "insufficient permissions" e o E2 entra em
##      chicken-and-egg: instalar o keyring precisa do keyring p/ verificar
##      a própria assinatura). Init ANTES de qualquer op de chave.
pacman-key --init >/dev/null 2>&1 || true
if ! pacman-key --list-keys "$ELITE_KEY" >/dev/null 2>&1; then
    pacman-key --recv-keys "$ELITE_KEY" --keyserver keyserver.ubuntu.com \
        || pacman-key --recv-keys "$ELITE_KEY" || true
    pacman-key --lsign-key "$ELITE_KEY" || true
fi

## [E2] keyring + mirrorlist v3 oficiais — OFFLINE-FIRST (v1.5.1 REAL).
##      O .ci/build.sh baixa os dois (listing us → pin; download cdn77 →
##      us) p/ o [elite-local], entregue DENTRO do chroot via overlay
##      (build.sh: "file:// resolve relativo ao root ativo"). Escada:
##      [elite-local] → pacman -U (mirror) → mirrorlist manual (a chave
##      já caiu via E1; o keyring empacotado é a forma canônica,
##      atualizável pelo pacman).
##
##      v1.5.1 — CURA do run #40/#41, com as DUAS causas provadas nos logs
##      (a segunda presente DESDE a v1.4, onde falhava em silêncio e a ISO
##      saía sem keyring — causa-raiz do "unknown trust" do burn test):
##        (a) o /etc/pacman.conf DESTE momento é o do PACOTE pacman: o
##            pacstrap -C NÃO copia o conf p/ o chroot (só -P faria) →
##            SEM [elite-local] → o -S dava "target not found" em TODA
##            run (v1.4 incluída) e caía no -U de rede sem ninguém ver;
##        (b) o commit de QUALQUER install in-chroot morria no CheckSpace:
##            o mtab lido pelo pacman (/etc/mtab → /proc/self/mounts do
##            chroot) NÃO lista entrada "/" → "could not determine root
##            mount point /" + "not enough free disk space" com 84G
##            livres (fonte: diskspace.c/sync.c do pacman — check_diskspace
##            é gated pelo CheckSpace e SÓ existe no caminho de install;
##            -R/-Sy nunca passam por ele).
##      Cura: conf efêmero = /etc/pacman.conf + [elite-local] (file://)
##      SEM CheckSpace → -S offline determinístico (repo dentro do chroot)
##      + commit sem a sonda de mtab. O conf do sistema fica intocado (E3
##      o reescreve logo a seguir); o -U de rede segue como fallback.
elite_latest() {
    curl -fsSL --max-time 30 "${ELITE_MIRROR}/repo/x86_64/cachyos/" 2>/dev/null \
        | grep -oE "$1-[0-9][^\"]*\.pkg\.tar\.zst" | sort -Vu | tail -1 || true
}
ELITE_PC_KR="$(mktemp)"
{
    cat /etc/pacman.conf
    printf '\n[elite-local]\nSigLevel = Never\nServer = file:///var/cache/elite-local\n'
} >"$ELITE_PC_KR"
sed '/^[[:space:]]*CheckSpace[[:space:]]*$/d' "$ELITE_PC_KR" >"${ELITE_PC_KR}.nc"
if ! pacman --config "${ELITE_PC_KR}.nc" -S --noconfirm cachyos-keyring cachyos-v3-mirrorlist; then
    ELITE_KEYRING_PKG="$(elite_latest cachyos-keyring)"
    [[ -n "$ELITE_KEYRING_PKG" ]] || ELITE_KEYRING_PKG="$ELITE_KEYRING_PINNED"
    ELITE_V3ML_PKG="$(elite_latest cachyos-v3-mirrorlist)"
    [[ -n "$ELITE_V3ML_PKG" ]] || ELITE_V3ML_PKG="$ELITE_V3ML_PINNED"
    if ! pacman --config "${ELITE_PC_KR}.nc" -U --noconfirm \
            "${ELITE_MIRROR}/repo/x86_64/cachyos/${ELITE_KEYRING_PKG}" \
            "${ELITE_MIRROR}/repo/x86_64/cachyos/${ELITE_V3ML_PKG}"; then
        ## Fallback: escreve o mirrorlist na mão (a chave já caiu via E1)
        printf 'Server = %s/repo/x86_64_v3/$repo\nServer = %s/repo/x86_64_v3/$repo\n' \
            "$ELITE_MIRROR" "$ELITE_MIRROR2" > /etc/pacman.d/cachyos-v3-mirrorlist
    fi
fi
rm -f "$ELITE_PC_KR" "${ELITE_PC_KR}.nc"

## [E2b] v1.5 — POPULAR o keyring do chroot (build/live/instalado).
##       Causa-raiz do "signature from CachyOS unknown trust" do burn
##       test: o E1 fazia recv+lsign da chave MESTRA (F3B6…) apenas — o
##       gnupg do airootfs nascia com UMA chave confiável, e os pacotes
##       do repo CachyOS vêm assinados pelos PACKAGER keys do keyring
##       completo. No LIVE isso é auto-curado (pacman-init.service do
##       archiso/archcraft roda `pacman-key --populate` SEM argumentos
##       sobre um tmpfs — popula TODOS os keyrings em
##       /usr/share/pacman/keyrings/, e o cachyos-keyring instalado
##       pelo E2 deposita os seus lá). Mas o SISTEMA INSTALADO copia o
##       gnupg DO SQUASHFS via unpackfs — e só a população AQUI coloca
##       as chaves CachyOS no disco do alvo. Belt-and-suspenders: o E10
##       re-popula no chroot do alvo na instalação.
##       GATE DURO: sem /usr/share/pacman/keyrings/cachyos.gpg o live
##       também quebraria (populate sem argumentos só popula o que
##       existe) — falha AQUI, no build, nunca no boot (filosofia Elite).
if [[ ! -f /usr/share/pacman/keyrings/cachyos.gpg ]]; then
    echo "ELITE-FAIL: cachyos-keyring não instalado (cachyos.gpg ausente) —" >&2
    echo "  o populate do live (pacman-init) E do instalado dependem dele" >&2
    exit 1
fi
pacman-key --populate archlinux cachyos || true

## [E2b.1] v2.10.16 · E29 — O SELO DO ROOT NO NASCIMENTO: o build ACABOU
##      de curar o keyring (populate acima) — semear agora o stamp de 24h
##      do craft-fix-keys significa: NENHUMA transação de keyring no live
##      (sem pacman-key de novo, sem pacman -Sy de rede, sem a transação
##      cujo hook de daemon-reload reinicia o pacman-init no meio do lock
##      — a doença que matou a verify da v2.10.15/16, runs 41070218496 e
##      41078548156). Economia real por boot de live: ~2min5s de CPU +
##      10-20MB de rede que o live pagava para RE-curar o que nasceu
##      curado. Vencido o guard, os timers/autostart retomam o trabalho
##      legítimo — cura real segue real.
##      v2.10.16.1 · E29.1 — A VERDADE SOBRE A 1ª TENTATIVA: selo plantado
##      SÓ em /root não valeu — o serviço systemd roda com $HOME não-
##      definido e o guard velho lia /.local/state (prova: run 41078548156
##      consumiu 2min5s CPU com o selo lá). Agora o craft-fix-keys resolve
##      root por caminho ABSOLUTO (cura no script) e AQUI o selo nasce nos
##      DOIS caminhos que o mundo lê: /root (serviço + root de sessão) e
##      /etc/skel (o home do liveuser e de todo usuário novo nasce dele —
##      o unpackfs copia /root ao instalado; o useradd -m copia o skel).
mkdir -p /root/.local/state/elite /etc/skel/.local/state/elite 2>/dev/null || true
date +%s > /root/.local/state/elite/keyring-refresh.stamp 2>/dev/null || true
date +%s > /etc/skel/.local/state/elite/keyring-refresh.stamp 2>/dev/null || true

## [E3] pacman.conf do SISTEMA: reescrito canônico e limpo (o customize do
##      Archcraft duplica [core]/[extra] no fim; aqui fica sem duplicatas).
##      Ordem: archcraft > cachyos(v2) > cachyos-v3 trio > core/extra/multilib
ELITE_PC="/etc/pacman.conf"
# [options] INTEIRO (header + diretivas) até a próxima seção. O awk
# antigo ('/^\[/{exit}') capturava os COMENTÁRIOS acima de [options] —
# o conf saía SEM seção nenhuma ("line 9: All directives must belong
# to a section" — matou o run #21; no #20 o mesmo bug se manifestou
# como "$arch sem Architecture"). Latente desde sempre: E3 só rodou
# de verdade no #20 (primeiro build a chegar ao customize).
awk '/^\[options\]/{opt=1; print; next}
     opt && /^\[/{exit}
     opt{print}' "$ELITE_PC" > /tmp/elite-pc-options
# fix #20: garante Architecture p/ o mirror $arch do [archcraft]
# (pacman fatal: "contains the '$arch' variable, but no 'Architecture'
# is defined"). Append dentro do bloco [options] (arquivo é só-options).
grep -q '^Architecture' /tmp/elite-pc-options \
    || printf 'Architecture = x86_64 x86_64_v3\n' >> /tmp/elite-pc-options
# [E88] A ATUALIZAÇÃO ÁGIL: downloads paralelos + cor. O default do pacman
# vem COMENTADO ('#ParallelDownloads = 5') = UM pacote por vez — o -Syu que
# 'parecia travado' no pacote grande. A casa escreve a palavra final:
# 5 em paralelo (o limite sadio) + Color (a leitura do terminal).
grep -q '^ParallelDownloads' /tmp/elite-pc-options \
    || printf 'ParallelDownloads = 5\n' >> /tmp/elite-pc-options
grep -q '^Color' /tmp/elite-pc-options \
    || printf 'Color\n' >> /tmp/elite-pc-options

# [E151] A FAXINA DE ENTRADA: o NoExtract poda na ORIGEM o que o sistema
# da casa nunca lê — páginas de man (o man-db já saiu no packages.remove;
# manter os ARQUIVOS é peso duplo), docs de pacote e gtk-doc. O E15 poda
# /usr/share/man do DISCO; este evita escrever para depois apagar.
grep -q '^NoExtract' /tmp/elite-pc-options \
    || printf 'NoExtract = usr/share/man/* usr/share/doc/* usr/share/gtk-doc/* usr/share/info/*\n' >> /tmp/elite-pc-options
# [E192 T2] O PACMAN -U DA CASA NÃO MORRE EM 'UNKNOWN TRUST': o
#      LocalFileSigLevel comanda a verificação de pacotes LOCAIS (o -U de
#      um .pkg.tar.zst baixado do canal testing da prerelease); herdando o
#      SigLevel Required de fábrica, o pacman -U de pacote SEM .sig
#      estourava 'missing required signature' e a casa não assina o repo
#      (SigLevel Never no [elite-local] — a coerência: o mesmo pacote
#      que instala pelo repo -S tem de instalar pelo -U local). Optional
#      é a fronteira EXATA: só pacotes locais; os repos remotos seguem
#      com a política de cada um (a casa Never, o Arch Required).
grep -q '^LocalFileSigLevel' /tmp/elite-pc-options \
    || printf 'LocalFileSigLevel = Optional\n' >> /tmp/elite-pc-options
{
    cat /tmp/elite-pc-options
    cat <<'EOL'

[archcraft]
# packages.archcraft.io é UNSIGNED (nenhum .sig no repo): Never = zero
# sondas db.sig/pacote.sig (curl 404 no primeiro -Sy do sistema instalado);
# mesma segurança que TrustAll para um repo sem assinaturas.
SigLevel = Never
Include = /etc/pacman.d/archcraft-mirrorlist

# >>> ELITE (E32 → E201 F1): os pacotes da casa atualizam pelo terminal
# TAMBÉM — o elite-system (o pacote único) e o iwgtk pinado da Política A,
# com o shim vendado de sempre (qt5-virtualkeyboard). A CI
# publica o repo como ASSETS da release única viva;
# 'releases/latest/download' SEMPRE aponta para a release que está no ar
# (lei: só uma vive — a URL nunca apodrece).
# O file:// abaixo é o db nascido COM a ISO (o E8 preserva só o db):
# sync nunca fica vermelho sem rede e no próprio build (o db de fábrica
# resolve antes de a release existir). Antes de ambos: casa vence em caso
# de empate (o pacote da ISO é o empacotamento da casa — consistência).
[elite-local]
SigLevel = Never
Server = https://github.com/Chrispsz/archcraft-elite/releases/latest/download
Server = file:///var/cache/elite-local
# <<< ELITE

# >>> ELITE: CachyOS — wiki.cachyos.org/features/optimized_repos
# Ordem: trio v3 ANTES do baseline (kernel linux-cachyos-bore existe nos dois:
# baseline 7.2.7 x86_64 vs v3 7.2.11 x86-64-v3 — pacman prefere o primeiro repo)
# v3: kernels, nvidia-open-dkms, gamescope
[cachyos-v3]
Include = /etc/pacman.d/cachyos-v3-mirrorlist

# v3: rebuilds do [core]
[cachyos-core-v3]
Include = /etc/pacman.d/cachyos-v3-mirrorlist

# v3: rebuilds do [extra]
[cachyos-extra-v3]
Include = /etc/pacman.d/cachyos-v3-mirrorlist

# v2 (baseline): keyring, cachyos-settings, rules (exclusivos)
# [v2.2: o dmemcg-booster saiu da ISO na fusão dos boosters]
[cachyos]
Server = https://us.cachyos.org/repo/x86_64/cachyos
Server = https://cdn77.cachyos.org/repo/x86_64/cachyos
# <<< ELITE

[core]
Include = /etc/pacman.d/mirrorlist

[extra]
Include = /etc/pacman.d/mirrorlist

# E109 — A LENTEGUICE DA VISÃO: o dump e QUALQUER view mostram esta
# linha como 'ultilib]' — a renderização come a abertura '[m' (o
# artefato que o POLIMENTO 4nsos nomeou; od no disco provou o padrão
# inteiro — a prova é o byte, não a tela; NÃO 'curar' o que está sadio).
[multilib]
Include = /etc/pacman.d/mirrorlist
EOL
} > "$ELITE_PC"
rm -f /tmp/elite-pc-options

## [E3b] Arquitetura: pacotes cachyos-v3 são arch "x86_64_v3" — o conf
##       do sistema precisa aceitar as duas (senão 'pacman -Syu' quebra)
if ! grep -qE '^Architecture = .*\bx86_64_v3\b' "$ELITE_PC"; then
    if grep -qE '^Architecture = ' "$ELITE_PC"; then
        sed -i -E 's|^Architecture = .*$|Architecture = x86_64 x86_64_v3|' "$ELITE_PC"
    else
        sed -i '/^\[options\]/a Architecture = x86_64 x86_64_v3' "$ELITE_PC"
    fi
fi

## [E4] Refresh das DBs (valida que os repos resolvem dentro do chroot)
## E32.3 — SEM MUTAÇÃO (a run 41256005824 provou a doença): o -Sy ao vivo
##      AQUI EM CIMA dos dbs que o pacstrap selou — a listagem do
##      mkarchcraftiso leu 'signature invalid' num db que o E4 tinha
##      acabado de baixar de mirror (cdn77 cronicamente desincronizado,
##      runs #17/#19) e substituiu NO /var/lib/pacman/sync do live: o FATAL
##      da forense nasceu aqui, não no pacstrap. A validação agora roda em
##      dbpath DESCARTÁVEL — a mesma escola do preflight v2.7 ('local db
##      vazio = visão do chroot'): prova que TODOS os repos resolvem,
##      substitui NADA. A 404 do [elite-local] é ESPERADA no build da tag
##      corrente (a release com os assets só existe DEPOIS do verde; a
##      partir da build seguinte, 'releases/latest' serve o repo da
##      release anterior e o sync fecha verde).
mkdir -p /tmp/elite-e4-db
pacman --dbpath /tmp/elite-e4-db -Sy --noconfirm || true

## [E11] v1.1 — NVIDIA dkms pré-compilado: VERIFICA + regenera o initramfs do live
##      ═════════════════════════════════════════════════════════════════
##      O pacstrap instalou nvidia-open-dkms (packages.add) e o hook do
##      dkms compilou os módulos contra o kernel BORE. Dois passos aqui:
##       1. GATE DURO: os módulos nvidia TÊM que existir para o kver BORE —
##          sem eles a entrada NVIDIA do live é um bootloader de mentira
##          (fail no build, nunca no boot do rig A).
##       2. REGEN do initramfs do live: o hook 90-mkinitcpio-install do
##          pacstrap roda ANTES do hook do dkms na mesma transação (ordem
##          alfabética: "90-..." < "dkms...") → a 1ª geração sai SEM
##          nvidia. Regeneramos aqui com o conf archiso recriado (o
##          customize upstream DELETOU /etc/mkinitcpio.conf.d antes deste
##          fragmento rodar — recriamos verbatim e limpamos depois: o
##          conf.d NÃO pode ir pro alvo, senão o drop-in archiso vence o
##          ALL_config do initcpio@elite na instalação — armadilha que o
##          E6b antigo documentava). Com o hook kms + módulos presentes,
##          UMA initramfs dá early-KMS nos DOIS rigs (o módulo do vendor
##          ausente apenas não binda — inerte).
ELITE_KVER=""
for _d in /usr/lib/modules/*cachyos-bore*; do
    [[ -d "$_d" ]] || continue
    ELITE_KVER="${_d##*/}"
    break
done
if [[ -n "$ELITE_KVER" ]]; then
    if ! ls /usr/lib/modules/"$ELITE_KVER"/updates/dkms/nvidia.ko* >/dev/null 2>&1; then
        echo "ELITE-FAIL: dkms NÃO compilou o nvidia para '$ELITE_KVER' —" >&2
        echo "  ver logs do pacstrap acima (headers ausentes? toolchain? fonte?)" >&2
        exit 1
    fi
    echo "E11: módulos nvidia presentes p/ $ELITE_KVER — regenerando initramfs do live (kms)"
    mkdir -p /etc/mkinitcpio.conf.d
    cat > /etc/mkinitcpio.conf.d/archiso.conf <<'EOARC'
HOOKS=(base udev microcode plymouth modconf kms memdisk archiso archiso_loop_mnt block filesystems keyboard)
COMPRESSION="xz"
COMPRESSION_OPTIONS=(-9e)
EOARC
    mkinitcpio -p linux-cachyos-bore
    rm -rf /etc/mkinitcpio.conf.d
else
    echo "ELITE-FAIL: kernel BORE não encontrado em /usr/lib/modules" >&2
    exit 1
fi

## [E5] Cirurgia no Calamares (efeito na INSTALAÇÃO, no sistema alvo):
##   a) unpackfs: a entrada do vmlinuz-linux stock vira a do BORE
##      (kernel único v1.1 — sem isto o alvo nasce sem kernel nenhum)
##   b) instância initcpio@elite gera o initramfs do BORE no alvo
##   c) packagechooser: sessão ÚNICA labwc (v1.0.3 — openbox/bspwm/sway fora
##      da ISO; a página "Desktop" apenas confirma o labwc)
##   d) autologin contextual: única escolha possível = labwc
##   e) chrooted_autologin.sh: branch --labwc (herda o slot do --everything)
##   f) btrfs como filesystem default (snapper + grub-btrfs = rollback real — v2.3.6: o rig provou que timeshift era promessa pela metade)
CC="/etc/calamares"
if [[ -d "$CC" ]]; then
    # a) unpackfs: a entrada upstream copia o vmlinuz-linux (stock) — que
    #    NÃO existe mais na ISO (kernel único BORE, v1.1). Substituímos a
    #    entrada no lugar (mesma linha, kernel BORE); fallback: append.
    if [[ -f "$CC/modules/unpackfs.conf" ]]; then
        if grep -qF 'vmlinuz-linux"' "$CC/modules/unpackfs.conf" \
           && ! grep -qF 'vmlinuz-linux-cachyos-bore' "$CC/modules/unpackfs.conf"; then
            sed -i 's|vmlinuz-linux"|vmlinuz-linux-cachyos-bore"|g' "$CC/modules/unpackfs.conf"
        elif ! grep -q 'vmlinuz-linux-cachyos-bore' "$CC/modules/unpackfs.conf"; then
            printf '%s\n' \
                '    -   source: "/run/archiso/bootmnt/arch/boot/x86_64/vmlinuz-linux-cachyos-bore"' \
                '        sourcefs: "file"' \
                '        destination: "/boot/vmlinuz-linux-cachyos-bore"' \
                >> "$CC/modules/unpackfs.conf"
        fi
    fi
    # a2) launch.sh × copytoram — A CAUSA-RAIZ DO BURN TEST v1.5 (provada
    #     com fonte primária): o launch.sh do Archcraft, ao detectar
    #     /run/archiso/copytoram, REESCREVE o unpackfs.conf com
    #       sed "s|…/x86_64/vmlinuz-linux|/usr/lib/modules/$KERNEL/vmlinuz|g"
    #     O padrão 'vmlinuz-linux' casa como PREFIXO do nosso kernel
    #     renomeado e deixa o sufixo órfão → source vira
    #     "/usr/lib/modules/<kver>/vmlinuz-cachyos-bore" — arquivo que NÃO
    #     existe (o real é 'vmlinuz', sem sufixo, no mesmo diretório).
    #     Resultado no rig do dono: "Configuração incorreta do unpackfs"
    #     (log termbin 9z69; ISO íntegra — sha256 conferido; conf correto
    #     DENTRO do squashfs). Alinhamos o padrão do sed do launch.sh com
    #     o kernel único BORE; o replacement segue apontando pro arquivo
    #     REAL ('vmlinuz', sem sufixo — localização canônica do pacote
    #     de kernel, verificada no squashfs da v1.5).
    if [[ -f "$CC/launch.sh" ]] && grep -q 'x86_64/vmlinuz-linux|/usr/lib/modules' "$CC/launch.sh"; then
        sed -i 's#boot/x86_64/vmlinuz-linux|#boot/x86_64/vmlinuz-linux-cachyos-bore|#' "$CC/launch.sh"
        echo "==> E5a2: launch.sh (copytoram) alinhado ao kernel BORE (fix do burn test v1.5)"
    elif [[ -f "$CC/launch.sh" ]] && ! grep -q 'x86_64/vmlinuz-linux-cachyos-bore|/usr/lib/modules' "$CC/launch.sh"; then
        echo "==> E5a2 AVISO: padrão do launch.sh mudou no upstream — conferir copytoram×BORE" >&2
    fi
    # b) initcpio@elite + REMOÇÃO do initcpio stock: o módulo upstream
    #    regenera o initramfs do kernel 'linux' no alvo — kernel que não
    #    existe mais (v1.1 single-kernel). Sem isto o Calamares ABORTA a
    #    instalação no mkinitcpio de um kernel ausente.
    if [[ -f "$CC/settings.conf" ]] && ! grep -q 'initcpio@elite' "$CC/settings.conf"; then
        sed -i '/config:   shellprocess_btrfs.conf/s/$/\n- id:       elite\n  module:   initcpio\n  config:   initcpio_elite.conf/' "$CC/settings.conf"
        sed -i '/^  - initcpio$/s/$/\n  - initcpio@elite/' "$CC/settings.conf"
        printf '%s\n' '---' 'kernel: linux-cachyos-bore' 'be_unsafe: false' \
            > "$CC/modules/initcpio_elite.conf"
    fi
    if grep -q '^  - initcpio$' "$CC/settings.conf"; then
        sed -i '/^  - initcpio$/d' "$CC/settings.conf"
    fi
    # c) packagechooser: itens openbox/bspwm/sway fora; everything vira labwc
    if [[ -f "$CC/modules/packagechooser.conf" ]]; then
        sed -i -e '/- id: openbox/,/openbox\.png/d' \
               -e '/- id: bspwm/,/bspwm\.png/d' \
               -e '/- id: sway/,/sway\.png/d' \
               -e 's|- id: everything|- id: labwc|' \
               -e 's|^      name: "Everything"|      name: "Archcraft Elite"|' \
               -e 's|^      description: "Install Everything.*|      description: "labwc (Wayland), rice Catppuccin Mocha — a sessão única da Elite, já instalada."|' \
               -e 's|^default: everything|default: labwc|' \
               "$CC/modules/packagechooser.conf"
    fi
    # d) autologin contextual: só existe uma escolha — labwc
    if [[ -f "$CC/modules/contextualprocess_autologin.conf" ]]; then
        awk '
          /^packagechooser_packagechooser:/ {
            print
            print "    labwc:"
            print "        - echo \"Setting labwc as session for autologin...\""
            print "        - /usr/bin/chrooted_autologin.sh --labwc"
            exit
          }
          { print }
        ' "$CC/modules/contextualprocess_autologin.conf" > /tmp/elite-cpa.conf
        cat /tmp/elite-cpa.conf > "$CC/modules/contextualprocess_autologin.conf"
        rm -f /tmp/elite-cpa.conf
    fi
    # e) chrooted_autologin.sh: --labwc (o slot --everything vira labwc;
    #    o corpo 'openbox' também vira 'labwc' — qualquer caminho legado
    #    configura a sessão certa). No-op de qualquer forma se /etc/sddm.conf
    #    não tem [Autologin] (o autologin real do live vem do drop-in .d/).
    if [[ -f /usr/bin/chrooted_autologin.sh ]]; then
        sed -i -e "s|--everything' ]]; then|--labwc' ]]; then|" \
               -e "s|enable_autologin 'openbox'|enable_autologin 'labwc'|g" \
               /usr/bin/chrooted_autologin.sh
    fi
    # f) btrfs default
    if [[ -f "$CC/modules/partition.conf" ]]; then
        sed -i 's|defaultFileSystemType: *"ext4"|defaultFileSystemType:  "btrfs"|' "$CC/modules/partition.conf"
    fi
    # g) v162 (Commit 5) — A LIMPEZA DO LIVE NO ÚLTIMO PASSO DO INSTALADOR
    #    (a ordem do dono: o sistema instalado NASCE sem resíduos de
    #    instalação — pacotes, usuários e arquivos EXCLUSIVOS do Live CD
    #    saem NO Calamares, não no primeiro boot). O módulo novo
    #    shellprocess@elite_limpeza entra no FIM da lista exec (antes do
    #    umount, o último passo upstream de sempre; sem o âncora, o
    #    fallback é o bootloader — e sem NENHUM dos dois o AVISO nomeia
    #    a ausência: a cirurgia NUNCA quebra o YAML por suposição) e
    #    chama o elite-limpeza-live ${ROOT} — o bin de casa com a
    #    lógica de verdade (a lição v1.7 do install-stage: variável de
    #    shell NÃO vive em YAML de Calamares). Idempotente por desenho
    #    (a reexecução é silêncio); o firstboot segue como 2ª camada
    #    (belt-and-suspenders — rigs de era convergem pela dose).
    if [[ -f "$CC/settings.conf" ]] && ! grep -q 'shellprocess_limpeza' "$CC/settings.conf"; then
        printf '%s\n' \
            '# v162 (Commit 5) — A LIMPEZA DO LIVE NO ALVO: o módulo final' \
            '# entrega o sistema instalado SEM resíduos (pacotes/usuários/' \
            '# arquivos exclusivos do Live CD). A lógica mora no bin de casa' \
            '# (elite-limpeza-live — shellcheck + bash -n na suíte; a lição' \
            '# v1.7: $ de shell NÃO vive em YAML de Calamares).' \
            '---' \
            'dontChroot: true' \
            'timeout: 600' \
            'verbose: false' \
            'script:' \
            '    - command: "/usr/local/bin/elite-limpeza-live ${ROOT}"' \
            'i18n:' \
            '     name: "Elite: limpeza do Live CD (o instalado nasce limpo)..."' \
            > "$CC/modules/shellprocess_limpeza.conf"
        if grep -qE '^  - umount$' "$CC/settings.conf"; then
            sed -i 's|^  - umount$|  - id: elite_limpeza\n    module: shellprocess\n    config: shellprocess_limpeza.conf\n  - umount|' "$CC/settings.conf"
            echo "==> E5g: shellprocess@elite_limpeza no FIM do exec (antes do umount — o instalado nasce sem resíduo do Live CD)"
        elif grep -qE '^  - bootloader$' "$CC/settings.conf"; then
            sed -i 's|^  - bootloader$|  - bootloader\n  - id: elite_limpeza\n    module: shellprocess\n    config: shellprocess_limpeza.conf|' "$CC/settings.conf"
            echo "==> E5g: shellprocess@elite_limpeza após o bootloader (âncora umount ausente — a limpeza fecha a instalação do mesmo jeito)"
        else
            echo "==> E5g AVISO: settings.conf sem os âncoras '- umount'/'- bootloader' — o módulo conf criou mas NÃO entrou na lista (conferir o upstream)" >&2
        fi
    fi
fi

## [E6] Preset do BORE p/ o sistema INSTALADO (default/fallback). No live ele
##      nasceu com hooks archiso (overlay + regen do E11); o initcpio@elite
##      do E5b usa ESTE preset no alvo — kernel ÚNICO da Elite (v1.1: o
##      linux.preset stock foi aposentado junto com o kernel stock).
cat > /etc/mkinitcpio.d/linux-cachyos-bore.preset <<'EOL'
# mkinitcpio preset file for the 'linux-cachyos-bore' package (Elite)
ALL_kver="/boot/vmlinuz-linux-cachyos-bore"
ALL_config="/etc/mkinitcpio.conf"

PRESETS=('default' 'fallback')

default_image="/boot/initramfs-linux-cachyos-bore.img"

fallback_image="/boot/initramfs-linux-cachyos-bore-fallback.img"
fallback_options="-S autodetect"
EOL
## v1.1 (build #51): o bloco upstream "Fix Initrd Generation in Installed
## System" que RODA ANTES deste fragmento recria o /etc/mkinitcpio.d/
## linux.preset incondicionalmente (cat > heredoc no customize deles) —
## o [6.3] do overlay apaga o arquivo ESTÁTICO do profile, mas este cat
## o ressuscita DENTRO do chroot na hora do build. Kernel único: o órfão
## morre aqui de novo (o gate verify-install das builds #48/#51 pega
## exatamente isso no squashfs → sistema instalado).
rm -f /etc/mkinitcpio.d/linux.preset

## [E7 → E200 F3] post-install do Archcraft: tira da lista de serviços
##      habilitados os que a Elite debloatou (avahi-daemon segue fora —
##      a descoberta de impressoras vive no cups-filters quando pedida).
##      O cups.service SAIU da lista vedada: a impressão VOLTOU pela
##      forma final §4 — mas SOB SOCKET (cups.socket no bloco E200
##      adiante: NUNCA cups.service, 0 MB em repouso).
ELITE_PIS="/usr/bin/chrooted_post_install.sh"
if [[ -f "$ELITE_PIS" ]]; then
    sed -i -e "s/'cups.service'//" -e "s/'avahi-daemon.service'//" "$ELITE_PIS"
fi

## [E8] Remove o repo local [elite-local] da ISO (só é necessário durante
##      o build). E32: os PKGs grandes saem, o DB MINÚSCULO FICA — o
##      [elite-local] do pacman.conf (E32) usa file:// como segundo Server;
##      com o db presente, o sync resolve SEM rede e antes de a release
##      publicar os assets (a URL GitHub é a fonte real de updates).
rm -f /var/cache/elite-local/*.pkg.tar.zst

## [E9] Sessão única labwc (v1.0.3): remove do skel as configs órfãs das
##      sessões/satélites que saíram (openbox, bspwm, polybar, tint2, rofi,
##      dunst, alacritty, kitty vieram do archcraft-skeleton). Sem isto o
##      home do liveuser nasce com diretórios mortos de apps que não existem.
##      Os configs Elite (labwc/fuzzel) permanecem; v1.1
##      também varre os configs órfãos da purga GTK3 (thunar/zathura/
##      mousepad/file-roller/blueman/pavucontrol vieram do skeleton).
for d in openbox bspwm polybar tint2 rofi dunst alacritty kitty zathura mousepad file-roller blueman pavucontrol yazi helix; do
    rm -rf "/etc/skel/.config/$d"
done

## [E12 → 1.0-120 F1] /etc/environment: app-layer moderna (MEGA PROMPT).
##       O upstream seta EDITOR=nano / BROWSER=firefox / TERMINAL=alacritty
##       (stale: alacritty saiu na v1.0.3). Sed no lugar (drift-friendly:
##       só as chaves mudam, o resto do arquivo upstream é preservado —
##       nunca overlay inteiro de arquivo alheio). 1.0-120 F1 (L-9): o
##       BROWSER da casa é o FIREFOX de [extra] (o brave-origin aposentou
##       na E199) e o MOZ_ENABLE_WAYLAND=1 nasce junto (o firefox
##       Wayland-nativo — sem ele o MOZ sobe pelo XWayland); a chave entra
##       UMA vez (grep-gated: rig/ISO que já a tem é domínio do dono).
ENVF="/etc/environment"
if [[ -f "$ENVF" ]]; then
    sed -i -e 's|^EDITOR=.*|EDITOR=nano|'   \
           -e 's|^BROWSER=.*|BROWSER=firefox|' \
           -e 's|^TERMINAL=.*|TERMINAL=foot|' "$ENVF"
    if ! grep -q '^MOZ_ENABLE_WAYLAND=1' "$ENVF"; then
        printf 'MOZ_ENABLE_WAYLAND=1\n' >> "$ENVF"
        echo "E12/1.0-120: MOZ_ENABLE_WAYLAND=1 no /etc/environment (o firefox sobe Wayland-nativo)"
    fi
    # F7 (1.0-126): o firefox veste o SSD da sessão (a titlebar é da
    # decoração do labwc, nunca a CSD do MOZ; grep-gated de sempre)
    if ! grep -q '^MOZ_GTK_TITLEBAR_DECORATION=system' "$ENVF"; then
        printf 'MOZ_GTK_TITLEBAR_DECORATION=system\n' >> "$ENVF"
        echo "E12/F7: MOZ_GTK_TITLEBAR_DECORATION=system no /etc/environment (o título da janela é a decoração da casa)"
    fi
    # F8 (1.0-127): as ARENAS do glibc fecham em 2 (zero arena de 8 MiB
    # vagando por thread das barras GTK — a retenção de RAM morre)
    if ! grep -q '^MALLOC_ARENA_MAX=2' "$ENVF"; then
        printf 'MALLOC_ARENA_MAX=2\n' >> "$ENVF"
        echo "E12/F8: MALLOC_ARENA_MAX=2 no /etc/environment (as arenas do glibc fecham em 2 — as barras devolvem a RAM)"
    fi
fi

## [E13] v1.2 — gpsd no live (burn test do dono: xgps/xgpsspeed no menu).
##       EVIDÊNCIA do pacman db da ISO v1.1: gpsd é dependência DURA do
##       waybar 0.15 (módulo gps compilado; remover com -Rdd mataria a
##       libgps e a barra NÃO abriria). A TENTATIVA -Rns abaixo falha
##       segura (transação inválida, nada é removido) e cobre o futuro:
##       se o waybar um dia deixar de depender, o gpsd some sozinho. A
##       cura REAL hoje: overrides NoDisplay p/ xgps/xgpsspeed no overlay
##       (/usr/local/share/applications — precedência XDG).
##       v1.5 — pesquisa de fontes primárias confirma a dependência:
##       archlinux.org/packages/extra/x86_64/waybar (0.15.0-3, "Dependencies
##       (47)" inclui gpsd; módulo GPS compilado desde o waybar 0.13.0,
##       meson 'gps' feature auto). Remover o gpsd = dock/menu bar mortas.
if command -v pacman >/dev/null 2>&1; then
    if pacman -Qq gpsd >/dev/null 2>&1; then
        pacman -Rns --noconfirm gpsd 2>/dev/null \
            || echo "ELITE E13: gpsd é dependência do waybar (libgps) — fica; xgps/xgpsspeed ocultos via NoDisplay" >&2
    fi
fi

## [E14 → E200 F3 → F29] O FIREWALL DEIXA A DOSE (a curadoria 1.0-149:
## o par ufw/gufw sai do packages.add — o netfilter segue no kernel, a
## instalação é SOB DEMANDA `sudo pacman -S ufw gufw`; o E14 de era
## removia o par do upstream, a F3 o devolveu vestido, a F29 o
## aposenta de vez — zero serviço no boot, zero GUI sem pedido).

## [E115] — O CHAVEIRO FORA DO LIVE E DA ISO (a palavra do dono: 'nem era
##       para ter esse chaveiro'). O gnome-keyring é o daemon da API
##       Secret Service que a BASE upstream trazia — não é o desktop
##       GNOME. Com o Brave da casa em --password-store=basic (E115,
##       mesmo commit), NINGUÉM o consulta: os popups gcr-prompter de
##       senha (o ×2 a cada boot do navegador) e o 'gkr-pam: couldn't
##       unlock' do journal morrem junto. O packages.remove corta a linha
##       do pacstrap; o -Rns abaixo cobre o caso de o upstream trazê-lo
##       por dependência de grupo (a escola E13/gpsd: falha segura — se
##       algo DE VERDADE depender dele, o pacman recusa e nada quebra;
##       o rig VIVO não remove em runtime: ninguém mais o acorda).
if command -v pacman >/dev/null 2>&1; then
    if pacman -Qq gnome-keyring >/dev/null 2>&1; then
        pacman -Rns --noconfirm gnome-keyring 2>/dev/null \
            || echo "ELITE E115: gnome-keyring é dependência de outro pacote — fica (o Brave em basic store não o acorda; réu nomeado no papel do build)" >&2
    fi
fi

## [E10] FIX DO BOOT DO SISTEMA INSTALADO (v1.0.4 · bug reportado no rig B)
##      ══════════════════════════════════════════════════════════════════
##      SINTOMA (GRUB, pós-instalação em btrfs):
##        error: kern/verifiers.c:grub_verifiers_open:156:
##               premature end of file /boot/vmlinuz-linux-cachyos-bore.
##        error: loader/i386/linux.c:grub_cmd_initrd:1882:
##               you need to load the kernel first.
##      CAUSA RAIZ (2 camadas, ambas do fluxo upstream do Calamares):
##       1. O install é UNPACKFS: o airootfs.sfs do LIVE é desempacotado
##          direto pro disco do alvo. Em btrfs, arquivos grandes podem
##          chegar TRUNCADOS — o próprio Archcraft já tem um workaround
##          (shellprocess@btrfs: "Copying kernel to target to fix BTRFS
##          boot issue") que recopia o vmlinuz-linux do pendrive… mas SÓ
##          o kernel STOCK. Nossa ISO boota o linux-cachyos-bore por
##          default → o vmlinuz do BORE ficava truncado no alvo → GRUB
##          "premature end of file" → sistema instalado não boota.
##       2. O initramfs-linux-cachyos-bore.img que o unpackfs copia é o
##          do LIVE (hooks ARCHISO — feitos pra achar a ISO de boot, não
##          o disco instalado). O módulo initcpio do Calamares regenera
##          APENAS o initramfs do kernel stock; o do BORE chegava ao alvo
##          com hooks de live → mesmo com o vmlinuz inteiro, o boot morria.
##      FIX (2 comandos no mesmo job, ANTES do grubcfg/bootloader — a
##      sequência do settings.conf upstream já executa shellprocess@btrfs
##      nesse ponto):
##       1. Recopia TODOS os vmlinuz-* do pendrive (fonte íntegra — é dela
##          que o live bootou) para os que existem no /boot do alvo.
##       2. Regenera o initramfs do BORE NO ALVO (arch-chroot + preset E6:
##          default/fallback com ALL_config=/etc/mkinitcpio.conf — o conf
##          que o módulo initcpiocfg do Calamares escreveu com hooks de
##          sistema). || true: best-effort, nunca aborta o install.
##      O marcador .kernel-copy-success do upstream é preservado.
if [[ -f /etc/calamares/modules/shellprocess_btrfs.conf ]]; then
    cat > /etc/calamares/modules/shellprocess_btrfs.conf <<'EOSB'
# SPDX-FileCopyrightText: no
# SPDX-License-Identifier: CC0-1.0
#
# ELITE v1.1→v1.7 — fix do boot instalado em btrfs (recopia TODOS os
# vmlinuz + regenera o initramfs do BORE) + ESPECIALIZAÇÃO POR GPU NA
# INSTALAÇÃO (AMD remove NVIDIA do alvo · NVIDIA modeset/fbdev · unknown
# não toca).
#
# v1.7 — A CLASSE DO BUG DO INSTALADOR MORTA POR CONTRATO: o Calamares
#   expande TODO $var/${var} de um `command:` inline contra ROOT/USER/LANG
#   + global storage ANTES de rodar o shell (doc oficial no header do
#   shellprocess_kms.conf: "It is not possible to get an un-escaped $ in
#   the shell command — either the command will fail because of undefined
#   variables, or you get a shell-escaped \$"). O YAML antigo usava
#   variáveis DE SHELL (${kv}/${kbase}/$v/$ELITE_GPU) → na máquina real:
#   "Could not run command. The commands use variables that are not
#   defined. Missing variables are: kv,kbase,kv,kbase,v,v." → Installation
#   Failed. O gate do CI não via porque reproduz a cadeia FORA do
#   Calamares. Toda a lógica agora vive no elite-install-stage (arquivo
#   real = semântica de shell de verdade, shellcheck+bash -n na suíte) e
#   o contrato da suíte varre os heredocs de .conf do Calamares com uma
#   allowlist de $ (tests/phases/40-integration.sh) — a classe não volta.
---
dontChroot: true
timeout: 9999
verbose: false
script:
    - command: "/usr/local/bin/elite-install-stage ${ROOT}"
i18n:
     name: "Elite: GPU profile + kernels + BORE initramfs (btrfs boot fix)..."
EOSB
fi

## [E15] v1.8.1 — DEBLOAT SISTÊMICO (conteúdo morto, não pacotes).
##      Pedido do dono ("debloat pra ir além, não só em pacotes"). As 4
##      podas abaixo são provadamente inertes em runtime:
##        a) /usr/share/locale fora de pt*/en* — a sessão do dono roda
##           pt/en; todo o resto é tradução de app morta no disco.
##           locale.alias (arquivo) e l10n/ (dados por-país) ficam.
##        b) locale.gen → EXATAMENTE en_US.UTF-8 + pt_BR.UTF-8 e re-gen:
##           o archive de locales (locale-archive) nasce do locale.gen
##           corrente — podar a lista e regenerar encolhe o arquivo de
##           ~100-200 MB (todas as locales) para ~1-2 MB. O dono ganha
##           pt_BR disponível de fábrica (LANG continua o do upstream —
##           o rice não muda). AUTO-CURA: se o locale-gen falhar, o
##           locale.gen upstream volta e re-gen; ELITE-FAIL se ainda
##           assim faltar locale (falha no build, nunca no boot).
##        c) man/info/doc/gtk-doc fora — nenhum binário lê isso em
##           runtime; licenças (/usr/share/licenses) FICAM (compliance).
##           Páginas voltam reinstalando o pacote (pacman -S <pkg>).
##        d) journald cap = drop-in estático 99-elite-cap.conf (overlay).
if [[ -f /etc/locale.gen ]]; then
    { grep -hE '^#?[[:space:]]*en_US\.UTF-8' /etc/locale.gen | head -1
      grep -hE '^#?[[:space:]]*pt_BR\.UTF-8' /etc/locale.gen | head -1
    } | sed 's/^#[[:space:]]*//' > /etc/locale.gen.elite
    if [[ $(grep -c '.' /etc/locale.gen.elite) -eq 2 ]]; then
        cp /etc/locale.gen /etc/locale.gen.upstream
        mv /etc/locale.gen.elite /etc/locale.gen
        locale-gen >/dev/null 2>&1 || true
        if ! locale -a 2>/dev/null | grep -qi 'en_US.utf8' \
           || ! locale -a 2>/dev/null | grep -qi 'pt_BR.utf8'; then
            echo "E15: locale-gen falhou com a lista podada — restaurando locale.gen upstream" >&2
            mv /etc/locale.gen.upstream /etc/locale.gen
            locale-gen >/dev/null 2>&1 || true
            locale -a 2>/dev/null | grep -qi 'en_US.utf8' \
                || { echo "ELITE-FAIL: locale ausente após auto-cura do E15 (locale-gen quebrado)" >&2; exit 1; }
        fi
        rm -f /etc/locale.gen.upstream
        echo "E15: locales = en_US.UTF-8 + pt_BR.UTF-8 (archive regenerado)"
    else
        rm -f /etc/locale.gen.elite
        echo "E15 AVISO: locale.gen sem as 2 entradas padrão — intocado (upstream mudou?)" >&2
    fi
fi
find /usr/share/locale -mindepth 1 -maxdepth 1 -type d \
    ! -name 'en*' ! -name 'pt*' ! -name 'l10n' -exec rm -rf {} + 2>/dev/null || true
rm -rf /usr/share/man /usr/share/info /usr/share/doc /usr/share/gtk-doc 2>/dev/null || true
echo "E15: locale/man/info/doc/gtk-doc podados (licenses intactas)"

## [E16] E126 — O TEMA DA CASA É O PAPPIRUS-DARK (a ordem do dono
##      19/nov: padronizar os ícones). A v2.2 vivia SEM tema (babel de
##      hicolor + Adwaita) — agora a ISO nasce com o Papirus e a guarda
##      o ESPERA: qualquer dir fora da família autorizada é avisado no
##      log (nomes variam entre versões de pacote — a suíte ancora o
##      resto).
for _iv in /usr/share/icons/*; do
    [[ -d "$_iv" ]] || continue
    # F14 (1.0-133): `default` entra na família — o index.theme do
    # cursor default da casa (Inherits=Bibata) mora lá e é NOSSO.
    case "$(basename "$_iv")" in
        Adwaita*|Bibata*|Papirus*|hicolor|locolor|default) ;;
        *) echo "E16 AVISO: tema de ícones fora da família da casa detectado: $(basename "$_iv") (o pacote mudou?)" >&2 ;;
    esac
done
echo "E16: tema de ícones da casa — Papirus-Dark (default) + base (Adwaita/hicolor) + cursor default (Bibata)"


## [E17] v1.8.2 → v159 — LACT: o PACOTE é de fábrica, o DAEMON é do
##      dono. O burn test da v1.8.1 (Service Setup inactive) fez de era
##      habilitar o lactd no build — a filosofia da v159 é outra: ZERO
##      daemon de hardware acordando sem ofício (a bancada provou o
##      notebook novo com o lactd comendo wakeups de mesa); o app segue
##      na gaveta com status honesto (o ícone do LACT nomeia o estado)
##      e o dono liga com um gesto — `sudo systemctl enable --now
##      lactd` — quando quiser o controle de fábrica do amdgpu. O
##      contra-cinto tira o wants de era (a ISO nova e o unpackfs do
##      alvo nascem limpos; o elite-tune re-avalia no firstboot).
if [[ -f /usr/lib/systemd/system/lactd.service ]]; then
    rm -f /etc/systemd/system/multi-user.target.wants/lactd.service 2>/dev/null || true
    if [[ ! -e /etc/systemd/system/multi-user.target.wants/lactd.service ]]; then
        echo "E17 v159: lactd DESLIGADO de fábrica (o LACT abre em leitura; o dono liga com um gesto — a bancada da v159 pediu silêncio de hardware)"
    else
        echo "ELITE-FAIL: o wants do lactd não saiu (fs somente-leitura?)" >&2
        exit 1
    fi
else
    echo "E17 AVISO: lactd.service ausente — o pacote do LACT segue na gaveta (pacote mudou?)"
fi


## [E25] F14 → v159 — O LIVE LIMPO: a manutenção de disco NÃO é da
##      MÍDIA (a v159 fecha a conta da bancada: o LiveCD subia com os
##      timers de manutenção no ar — paccache varrendo o cache da SESSÃO
##      e o fstrim dando TRIM na MÍDIA USB/CD de quem só quer instalar);
##      os timers agora são do INSTALADO — o elite-install-stage liga o
##      paccache.timer sempre (a higiene do cache é universal) e o
##      fstrim.timer SÓ em raiz de SSD/NVMe (ROTA=0: TRIM em HD mecânico
##      é ruído no journal e desgaste zero de ganho — o juiz é o
##      /sys/block do disco da raiz). O timesyncd SEGUE no build (o NTP
##      é da REDE, não do disco — sem relógio o TLS quebra APÓS boot e a
##      rede da casa vira miragem; o live precisa dele também).
##      Guard por unidade: pacote mudou = aviso honesto e segue.
if [[ -f /usr/lib/systemd/system/systemd-timesyncd.service ]]; then
    mkdir -p /etc/systemd/system/multi-user.target.wants
    ln -sf /usr/lib/systemd/system/systemd-timesyncd.service \
        /etc/systemd/system/multi-user.target.wants/systemd-timesyncd.service
    if [[ -e /etc/systemd/system/multi-user.target.wants/systemd-timesyncd.service ]]; then
        echo "E25 v159: systemd-timesyncd habilitado no build (o NTP é da rede — o live e o instalado herdam); paccache/fstrim ficam para o install-stage (o live NÃO faz manutenção de disco)"
    else
        echo "ELITE-FAIL: symlink do timesyncd não criado (fs somente-leitura?)" >&2
        exit 1
    fi
else
    echo "E25 AVISO: systemd-timesyncd.service ausente (systemd mudou?) — a habilitação segue no elite-post-upgrade do rig"
fi
# v159 — O CONTRA-CINTO: os wants de era SAEM da moldura do live (o rig
# que recebeu a ISO de uma build antiga pelo unpackfs podia herdar os
# symlinks; a nascença é limpa e o contracinto garante)
rm -f /etc/systemd/system/timers.target.wants/paccache.timer \
      /etc/systemd/system/timers.target.wants/fstrim.timer 2>/dev/null || true


## [E18] v2.3.2 — HIGIENE DO post_install UPSTREAM (log do Calamares do
##      dono, 25/out — três ruídos que se repetem EM TODA instalação):
##   a) [E200 F3 → F29] O ufw saiu da ISO de novo (a curadoria 1.0-149:
##      o script upstream pode tentar habilitar o ufw.service — o rm do
##      cinto F29 abaixo ceifa o wants na nascença; o pacote não está
##      na dose, a tentativa do upstream cai no vazio).
##   b) "error: target not found: nvidia-open" — o caminho "sem NVIDIA"
##      tenta remover o pacote 'nvidia-open' (nome pré-compilado do
##      kernel stock, packages.remove v1.1); o real da Elite é
##      nvidia-open-dkms. Nome trocado = a transação -Rns inteira volta
##      a remover de primeira (e o log fica limpo).
##   c) "which: command not found" (chrooted_post_install.sh:315 e o
##      grubcfg do Calamares: `which dracut/plymouth` → exit 127) — a
##      ISO não traz o binário `which`; entrou no packages.add (core,
##      ~20 KB — dependência de fato dos scripts do upstream).
ELITE_PIS="/usr/bin/chrooted_post_install.sh"
ELITE_PIL="/usr/bin/post_install.sh"
for _pis in "$ELITE_PIS" "$ELITE_PIL"; do
    [[ -f "$_pis" ]] || continue
    if grep -qE 'nvidia-open([^-a-zA-Z0-9_]|$)' "$_pis"; then
        sed -i -E 's/nvidia-open([^-a-zA-Z0-9_]|$)/nvidia-open-dkms\1/g' "$_pis"
        echo "E18b: nvidia-open → nvidia-open-dkms no post_install ($(basename "$_pis")) — nome real do pacote"
    fi
done


## [E19] v2.3.2 — POLIMENTO DO CALAMARES (warnings/banner do log 25/out):
##   a) partition.conf: *defaultPartitionTableType* unset gera warning a
##      cada install. A lista ["gpt","msdos"] REPRODUZ EXATAMENTE o
##      comportamento automático atual (GPT em UEFI, msdos em BIOS) —
##      zero mudança de comportamento, warning morto.
##   b) users.conf: 'nonempty: true' é IGNORADO na 3.4 (o Calamares avisa;
##      pede minLength: 1 — semântica idêntica, warning morto).
##   c) branding: o slideshow default gira "Next slide" a cada 5s durante
##      a instalação inteira (CPU + spam de log — diretriz do dono:
##      debloat dos banners). Slide ÚNICO estático, zero dependências
##      além do QtQuick, nas cores do rice (Catppuccin Mocha).
if [[ -f "$CC/modules/partition.conf" ]] && ! grep -q '^defaultPartitionTableType:' "$CC/modules/partition.conf"; then
    printf '\n# ELITE E19a: explícito e idêntico ao automático (GPT em UEFI, msdos em BIOS)\ndefaultPartitionTableType: [ "gpt", "msdos" ]\n' >> "$CC/modules/partition.conf"
    echo "E19a: defaultPartitionTableType explícito (gpt/msdos) — warning morto"
fi
if [[ -f "$CC/modules/users.conf" ]] && grep -q 'nonempty: true' "$CC/modules/users.conf" \
    && ! grep -q 'minLength:' "$CC/modules/users.conf"; then
    sed -i 's/nonempty: true/minLength: 1/' "$CC/modules/users.conf"
    echo "E19b: users.conf nonempty → minLength: 1 (semântica idêntica na 3.4)"
fi
if [[ -d "$CC/branding/archcraft" ]]; then
    # slide único (sem $ no corpo — heredoc quoted; QML sem dependência de
    # calamares.slideshow: carrega com qualquer slideshowAPI)
    cat > "$CC/branding/archcraft/show.qml" <<'EOQML'
// ELITE E19c: banner único estático (o slideshow default girava "Next
// slide" a cada 5s durante a instalação — CPU e spam de log à toa).
import QtQuick 2.15;
Rectangle {
    id: root
    color: "#1e1e2e"
    Text {
        anchors.centerIn: parent
        color: "#cdd6f4"
        font.pixelSize: 26
        text: qsTr("Archcraft Elite — instalando o sistema…")
    }
}
EOQML
    if [[ -f "$CC/branding/archcraft/branding.desc" ]]; then
        if grep -q '^slideshow:' "$CC/branding/archcraft/branding.desc"; then
            sed -i 's|^slideshow:.*|slideshow: "show.qml"|' "$CC/branding/archcraft/branding.desc"
        else
            sed -i '/^slideshowAPI:/i slideshow: "show.qml"' "$CC/branding/archcraft/branding.desc"
        fi
        # 1.0-103 — o heredoc pyyaml morre; o JUIZ DE CASA veste o gate
        # (craft-audit viaja no pacote — o pacstrap o instala ANTES do
        # customize rodar no chroot)
        if command -v craft-audit >/dev/null 2>&1 \
           && craft-audit yaml "$CC/branding/archcraft/branding.desc" 2>/dev/null; then
            echo "E19c: slideshow do Calamares = banner único estático (branding.desc YAML válido)"
        else
            echo "E19c AVISO: branding.desc não parseou como YAML (juiz ausente ou mudou?) — conferir no build" >&2
        fi
    else
        echo "E19c: show.qml mínimo escrito (branding.desc ausente — upstream mudou o layout?)"
    fi
fi


## [E20] v2.3.5 — FIM DA PALESTRA DO SUDO (print do dono, out/2026: o
##      "Presumimos que você recebeu as instruções de sempre do
##      administrador local…" no primeiro sudo de cada boot/TTY é ruído,
##      não segurança — o dono pediu limpo: "eu não quero isso"). O
##      `Defaults !lecture` mata a lição sem tocar no resto do sudoers.
##      Validado com visudo -cf (arquivo ruim NUNCA entra no sudoers.d —
##      um sudoers quebrado derruba TODA a elevação do sistema).
if [[ -d /etc/sudoers.d ]] && ! grep -qs '!lecture' /etc/sudoers.d/*; then
    printf '%s\n' '# ELITE E20: sem a palestra do sudo (ruído, não segurança)' \
        'Defaults !lecture' > /etc/sudoers.d/99-elite-lecture
    chmod 0440 /etc/sudoers.d/99-elite-lecture
    if command -v visudo >/dev/null 2>&1; then
        if visudo -cf /etc/sudoers.d/99-elite-lecture >/dev/null 2>&1; then
            echo "E20: palestra do sudo desligada (Defaults !lecture — visudo OK)"
        else
            echo "ELITE-FAIL: sudoers.d/99-elite-lecture inválido (visudo)" >&2
            rm -f /etc/sudoers.d/99-elite-lecture
            exit 1
        fi
    else
        echo "E20: Defaults !lecture escrito (visudo ausente no chroot — conferir no build)"
    fi
fi


## [E21] v2.9.0 — A GAVETA LIMPA (pedido do dono, rig v2.8.0: "oculta esses
##      programas como xarchiver, gtk settings e etc que não precisa ficar
##      na gaveta de aplicativos pois tem um acesso melhor de alguma forma
##      ou são extensões, tipo o programa de documentos abrir pelo
##      explorador de arquivos"). Helpers/extensões/demos saem DA GAVETA
##      sem morrer: NoDisplay=true esconde do drawer (nwg-drawer respeita)
##      e de TODOS os menus de aplicativo, mas Exec/Icon/MimeType ficam
##      INTACTOS — abrir um .7z no Thunar, um PDF pelo explorador ou o
##      editor avançado de rede (W-n) segue funcionando IGUAL. É BUILD-TIME
##      (o customize roda no chroot após o pacstrap): o sed insere a chave
##      DENTRO do grupo [Desktop Entry] (appending no fim do arquivo cairia
##      num grupo [Desktop Action …] e seria ignorado). Idempotente (grep).
if [[ -d /usr/share/applications ]]; then
    _elite_hidden=0
    for _dd in \
        /usr/share/applications/xarchiver.desktop \
        /usr/share/applications/thunar-bulk-rename.desktop \
        /usr/share/applications/papers.desktop \
        /usr/share/applications/nm-connection-editor.desktop \
        /usr/share/applications/gtk3-demo.desktop \
        /usr/share/applications/gtk3-widget-factory.desktop \
        /usr/share/applications/gtk3-icon-browser.desktop; do
        [[ -f "$_dd" ]] || continue
        grep -qs '^NoDisplay=true' "$_dd" && continue
        sed -i '/^\[Desktop Entry\]/a NoDisplay=true' "$_dd"
        _elite_hidden=$((_elite_hidden + 1))
        echo "E21: oculto da gaveta (NoDisplay): $_dd"
    done
    echo "E21: gaveta limpa — $_elite_hidden helper(s)/demo(s) fora da grade de apps"
else
    echo "E21 AVISO: /usr/share/applications ausente no chroot — gaveta NÃO limpa" >&2
fi

## [E22] v2.10.8 — A IDENTIDADE DA ELITE NO PAPEL (dump d33o: o instalado
##      responde PRETTY_NAME="Archcraft" seco — o dono não vê a distro em
##      lugar NENHUM, nem hostname de marca, e o forense julga 'sistema
##      alheio'). O os-release do chroot é o do BASE Archcraft; aqui a
##      marca entra (PRETTY_NAME + VARIANT) — o unpackfs copia o root
##      inteiro, o INSTALADO herda a identidade. Sem número de versão no
##      PRETTY_NAME: número muda por release e o papel não mente nem aqui.
if [[ -f /usr/lib/os-release ]]; then
    sed -i 's/^PRETTY_NAME=.*/PRETTY_NAME="Archcraft Elite"/' /usr/lib/os-release
    grep -q '^VARIANT=' /usr/lib/os-release || \
        printf 'VARIANT="Elite Edition"\nVARIANT_ID="elite"\n' >> /usr/lib/os-release
    echo "E22: os-release marcado — $(grep PRETTY_NAME /usr/lib/os-release)"
else
    echo "E22 AVISO: /usr/lib/os-release ausente — identidade NÃO marcada" >&2
fi


## [E23] v158 → v162 — O ECOSSISTEMA GRÁFICO DE PACOTES PRÉ-INSTALADO (a
##      ordem do dono, dump v2.13: 'Garanta Flathub habilitado por padrão
##      e pré-instale o Gear Lever (integração automática de AppImages ao
##      menu e à dock)'). v158 (1.0-158) — A RESTAURAÇÃO; v162 (Commit 5) —
##      O FECHAMENTO HONESTO: a colheita v162 ceifou o yay E o gearlever
##      (o paru é o único ajudante AUR e o AppImage abre pela própria mão
##      da Loja — o botão do cachyos-packageinstaller integra AppImage ao
##      menu/dock SEM app dedicado); o E23 para de pré-instalar o app de
##      era e fica com o ofício de SEMPRE: o remote do Flathub NASCE na
##      ISO pelo hook elite-flathub (o pacstrap instala o flatpak → o
##      hook dispara AQUI no chroot) — o mundo Flatpak fica à mão SEM
##      app de fábrica (a Loja instala o que o dono pedir, quando pedir).
##      BEST-EFFORT por desenho: rede no build é conveniência, não
##      contrato — falha de Flathub NUNCA mata a build (o papel da ISO
##      registra a ausência).
if command -v flatpak >/dev/null 2>&1; then
    if flatpak remotes 2>/dev/null | grep -q '^flathub'; then
        echo "E23: remote Flathub presente (hook elite-flathub do pacstrap — v162: o mundo Flatpak à mão, ZERO app de fábrica; o gearlever de era saiu com a colheita e a Loja abre o AppImage pela própria mão)"
    else
        echo "E23 AVISO: remote Flathub ausente no chroot (o hook do pacstrap não rodou?) — a Loja cobre os rigs" >&2
    fi
else
    echo "E23 AVISO: flatpak ausente no chroot — ecossistema de fábrica PULADO" >&2
fi


## [E24] E190 T1 — O BOOT EXTREMO DA LIVE (a auditoria do systemd-analyze
##      do rig: o loader de 10s, o coolercontrold prendendo 2,369s, o
##      choose-mirror/NM-wait-online/wpa_supplicant/lvm2-monitor
##      habilitados sem ofício — a LIVE veste o MESMO desenho do
##      instalado: o unpackfs copia o /etc daqui pro alvo, um gesto
##      veste os dois mundos). O ln -sf DIRETO é a lei do build em
##      container SEM PID 1 (a mesma escola do E17).
##   a) MÁSCARAS: choose-mirror.service (a escolha de espelho é da
##      LIVE de série — o mirrorlist é baked; o reflector do
##      craft-update é a porta) e NetworkManager-wait-online.service
##      (o desktop NUNCA espera a rede levantar — E132);
##   b) wpa_supplicant.service: DISABLE (só remove o wants do boot —
##      NUNCA mask: o ConnMan o ativa POR DEMANDA no D-Bus
##      (fi.w1.wpa_supplicant1 — E195 T2) e o Wi-Fi da Live segue vivo);
##   c) lvm2-monitor.service: DISABLE (a Live não tem volumes LVM —
##      o polling não paga pedágio; o INSTALADO re-avalia pelo
##      elite-post-transaction com o vgs na mão);
##   d) coolercontrold.service: NASCE DESLIGADO (v160 — E202: o default-
##      off da casa; ver o bloco E202 abaixo — o autostart é OPT-IN do
##      dono pelo marcador, nunca desenho de fábrica).
_e24_masked=0
for _e24_u in choose-mirror.service NetworkManager-wait-online.service; do
    # a máscara veste quando a unit existe em QUALQUER endereço (o
    # choose-mirror de perfil archiso mora no /etc — a máscara /dev/null
    # no MESMO caminho o substitui; o alvo já-mascarado é idempotente)
    if [ -e "/usr/lib/systemd/system/$_e24_u" ] || [ -e "/lib/systemd/system/$_e24_u" ] \
        || { [ -e "/etc/systemd/system/$_e24_u" ] && [ ! -L "/etc/systemd/system/$_e24_u" ]; }; then
        ln -sfn /dev/null "/etc/systemd/system/$_e24_u"
        _e24_masked=$((_e24_masked + 1))
    elif [ -L "/etc/systemd/system/$_e24_u" ] \
        && [ "$(readlink "/etc/systemd/system/$_e24_u" 2>/dev/null)" = "/dev/null" ]; then
        _e24_masked=$((_e24_masked + 1))   # já mascarado de build passado (idempotente)
    fi
done
if (( _e24_masked > 0 )); then
    echo "E24: $_e24_masked unit(s) MASCARADA(S) (choose-mirror + NM-wait-online — o boot da Live não espera rede morta)"
fi
for _e24_u in wpa_supplicant.service lvm2-monitor.service; do
    rm -f "/etc/systemd/system/multi-user.target.wants/$_e24_u" \
        "/etc/systemd/system/sysinit.target.wants/$_e24_u" 2>/dev/null || true
done
echo "E24: wpa_supplicant/lvm2-monitor FORA do boot da Live (o ConnMan ativa o wpa por demanda — E195 T2; a Live não tem LVM)"
# E195 T2 → E200 F2 → v164 — A REDE NATIVA VESTE A NASCENÇA (o ConnMan
# aposenta COM o NetworkManager: a pilha 100% userspace-do-systemd assume
# — o iwd é o rádio, o networkd veste o link, o resolved veste o DNS; o
# ln -sf direto é a lei do build sem PID 1). O connman.service NUNCA
# entra no wants (a remoção idempotente garante que o fóssil de era não
# renasça no boot da Live); o wpa_supplicant segue FORA (o iwd é o
# supplicant).
# v164 — O iwd SAI da fila do multi-user.target (a evidência do
# dump-profundo-v163 §8: o iwd @1.412s +88ms era o ÚLTIMO da fila com o
# graphical.target em 1.520s — a meta sub-1.4s exige o rádio FORA do
# caminho crítico): a regra 61-elite-radio.rules do airootfs puxa o
# iwd pelo DISPOSITIVO (SYSTEMD_WANTS na interface wlan — a rede é
# EVENTO, E132: as redes conhecidas religam sozinhas quando o rádio
# fala com o hardware); o networkd e o resolved SEGUEM na fila (são
# rápidos e paralelos). O fóssil do wants de era é ceifado idempotente.
for _e200_p in systemd-networkd.service systemd-resolved.service; do
    for _e200_base in /usr/lib/systemd/system /lib/systemd/system; do
        [ -e "${_e200_base}/${_e200_p}" ] || continue
        mkdir -p /etc/systemd/system/multi-user.target.wants
        ln -sfn "${_e200_base}/${_e200_p}" "/etc/systemd/system/multi-user.target.wants/${_e200_p}"
        echo "E200: ${_e200_p} ENABLED na nascença (a pilha nativa da casa)"
        break
    done
done
unset _e200_p _e200_base
# v164 — o fóssil do iwd no wants de era NUNCA renasce (a regra do
# udev é a dona do rádio agora — o boot não espera a rede)
rm -f /etc/systemd/system/multi-user.target.wants/iwd.service 2>/dev/null || true
# o fóssil de era (connman/NM/wpa no wants) nunca renasce no boot
for _e200_r in connman.service NetworkManager.service wpa_supplicant.service NetworkManager-wait-online.service; do
    rm -f "/etc/systemd/system/multi-user.target.wants/${_e200_r}" 2>/dev/null || true
done
unset _e200_r
# F5 (1.0-124) — A IMPRESSÃO SAIU DA DOSE INTEIRA (a diretriz da
# frente 5: o live e o instalado não carregam cups/sane — a linha de
# impressão instala SOB DEMANDA pela FORMA-FINAL §3; o socket de
# nascença de era morre JUNTO: nenhum cups.socket no wants da ISO,
# nenhuma descoberta de impressora acordando serviço em repouso)
# E200 F3 — O RESOLV.CONF DO RESOLVED (o systemd-resolved veste o DNS:
# o stub 127.0.0.53 é o endereço canônico; o link idempotente cobre o
# chão que o pacote veste por preset)
ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf 2>/dev/null || true
# F29 (1.0-149) — O FIREWALL SAI DA NASCENÇA (a curadoria de pacotes:
# o par ufw/gufw deixou a dose — o netfilter segue no kernel para quem
# pede; o wants de era nunca acorda o ufw.service num boot da casa)
rm -f "/etc/systemd/system/multi-user.target.wants/ufw.service" 2>/dev/null || true
# E201 Complemento — O POLKIT ALINHADO NA NASCENÇA (o pacman -Qkk polkit
# LIMPO é o contrato da ISO instalada: as pastas de regras nos DOIS
# endereços nascem root:polkitd 0750 — a conta polkitd é dynamic-user,
# o GID se resolve no chão de CADA instalação, por isso a vestimenta é
# do customize do build e dos scriptlets da dose, nunca do package())
if getent group polkitd >/dev/null 2>&1; then
    for _e201_pk in /etc/polkit-1/rules.d /usr/share/polkit-1/rules.d; do
        [ -d "$_e201_pk" ] || continue
        if chown -R root:polkitd "$_e201_pk" 2>/dev/null \
           && chmod 750 "$_e201_pk" 2>/dev/null; then
            echo "E201: $_e201_pk alinhado root:polkitd 0750 (o Qkk polkit cala desde a nascença)"
        fi
    done
    unset _e201_pk
fi
# E202 (v160) — O COOLERCONTROL NASCE DESLIGADO (a auditoria do rig: o
# coolercontrold.service comia 2,286s dos 3,774s do userspace — 61% do
# boot — com o journal ainda nomeando o liqctld Python morto e a sonda
# Super-I/O bloqueada pelo lockdown LSM; a era E190 só TROCAVA a vaga
# de wants, o daemon continuava ACORDANDO em todo boot sem ninguém ter
# pedido). A lei nova: o serviço NUNCA autostarta por desenho — a vaga
# em graphical.target.wants SÓ nasce quando o MARCADOR de opt-in vive
# no chão do build (na Live/ISO ele não existe: nasce OFF; o dono veste
# DEPOIS com um toque —
#     touch /etc/elite/coolercontrol-autostart      (a máquina inteira)
#     touch ~/.config/elite/coolercontrol-autostart (o usuário dele)
# e o elite-post-transaction/elite-tune erguem a vaga no mesmo gesto).
# Sem marcador: as DUAS vagas de wants saem (multi-user da era E138 +
# graphical da era E190) — o pacote, o .desktop e o drop-in
# After=graphical.target FICAM (o GUI abre o serviço SOZINHO na demanda
# — usar É opt-in; o drop-in só ordena o acordar DEPOIS do desktop).
if [ -e /usr/lib/systemd/system/coolercontrold.service ] || [ -e /lib/systemd/system/coolercontrold.service ]; then
    _e202_optin=0
    if [ -e /etc/elite/coolercontrol-autostart ]; then
        _e202_optin=1
    fi
    for _e202_h in /home/*/.config/elite/coolercontrol-autostart; do
        if [ -e "$_e202_h" ]; then
            _e202_optin=1
            break
        fi
    done
    unset _e202_h
    rm -f /etc/systemd/system/multi-user.target.wants/coolercontrold.service 2>/dev/null || true
    if [ "$_e202_optin" = 1 ]; then
        mkdir -p /etc/systemd/system/graphical.target.wants
        _e202_cc=""
        for _e202_p in /usr/lib/systemd/system/coolercontrold.service /lib/systemd/system/coolercontrold.service; do
            [ -e "$_e202_p" ] && _e202_cc="$_e202_p" && break
        done
        if [ -n "$_e202_cc" ]; then
            ln -sfn "$_e202_cc" /etc/systemd/system/graphical.target.wants/coolercontrold.service
            echo "E202: coolercontrold com MARCADOR de opt-in no chão — vaga em graphical.target.wants criada (o desejo explícito de quem constrói)"
        fi
        unset _e202_cc
    else
        rm -f /etc/systemd/system/graphical.target.wants/coolercontrold.service 2>/dev/null || true
        echo "E202: coolercontrold NASCE DESLIGADO (default-off v160 — os 2,286s do boot voltam pro dono; opt-in: touch /etc/elite/coolercontrol-autostart)"
    fi
    unset _e202_optin
fi
unset _e24_u _e24_masked

## [E26] F16 (1.0-135) — O SECRET SERVICE DESTRANCADO NA NASCENÇA: as
##       linhas pam_gnome_keyring no /etc/pam.d/sddm do LIVE (o arquivo é
##       DO PACOTE sddm — nunca de overlay airootfs, a lei E57 de um dono
##       por caminho; a vestimenta é AQUI no chroot, pós-pacstrap, e nos
##       rigs vivos pelo elite-post-upgrade 5c). O `optional` deixa a
##       stack de pé mesmo sem o módulo; o keyring de login destrava com
##       a senha do login e os launchers (Steam/Heroic/Epic, nativos e
##       Flatpaks) persistem tokens OAuth SEM prompt no meio da sessão.
if [ -f /etc/pam.d/sddm ] && command -v gnome-keyring-daemon >/dev/null 2>&1 \
    && ! grep -q 'pam_gnome_keyring.so' /etc/pam.d/sddm 2>/dev/null; then
    _e26_ok=1
    if grep -q '^auth       include    system-login' /etc/pam.d/sddm 2>/dev/null; then
        sed -i '/^auth       include    system-login/a auth       optional   pam_gnome_keyring.so' /etc/pam.d/sddm 2>/dev/null || _e26_ok=0
    fi
    if grep -q '^session    include    system-login' /etc/pam.d/sddm 2>/dev/null; then
        sed -i '/^session    include    system-login/a session    optional   pam_gnome_keyring.so auto_start' /etc/pam.d/sddm 2>/dev/null || _e26_ok=0
    fi
    # o grep fecha o contrato (o sed promete, o grep prova): só canta
    # vitória com as DUAS linhas VIVAS no papel
    if [ "$_e26_ok" = 1 ] \
        && grep -q '^auth       optional   pam_gnome_keyring.so' /etc/pam.d/sddm 2>/dev/null \
        && grep -q '^session    optional   pam_gnome_keyring.so auto_start' /etc/pam.d/sddm 2>/dev/null; then
        echo "E26: pam_gnome_keyring vestiu o sddm (o Secret Service destranca no login — F16)"
    else
        echo "E26: AVISO — o pam do sddm não vestiu (padrão upstream mudou? conferir à mão)"
    fi
    unset _e26_ok
fi

## [E27] F16 (1.0-135) — O DUAL-BOOT MESTRE NO /etc/default/grub DO LIVE:
##       GRUB_DISABLE_OS_PROBER=false como LINHA ATIVA (o pacote grub
##       entrega o knob comentado; o stage descomenta no alvo e a dose
##       veste os rigs — AQUI é o cinto da ISO: o arquivo /etc/default/
##       grub é DO PACOTE (nunca overlay, a lei E57), a linha ativa da
##       casa entra no chroot pós-pacstrap e o unpackfs a leva para o
##       sistema instalado; o grub-mkconfig do Calamares já nasce vendo
##       o Windows ao lado).
if [ -f /etc/default/grub ] \
    && ! grep -qE '^GRUB_DISABLE_OS_PROBER=false' /etc/default/grub 2>/dev/null; then
    if printf 'GRUB_DISABLE_OS_PROBER=false\n' >> /etc/default/grub 2>/dev/null; then
        echo "E27: GRUB_DISABLE_OS_PROBER=false cravado no /etc/default/grub do live (o dual-boot nasce visível — F16)"
    fi
fi

## [E42] v157 (1.0-157) — O CALAMARES INTELIGENTE DA CASA (a ISO é universal,
##       o ALVO veste só o que a máquina É — o elite-install-stage decide):
##       a) btrfs segue o default (E5f) COM O LAYOUT NOMEADO da casa: @ (raiz),
##          @home, @log, @pkg e @snapshots — o snapper + grub-btrfsd do
##          primeiro boot (E136) moram no @snapshots; o ext4 segue como
##          opção limpa no seletor (quem escolhe ext4 NÃO recebe pilha de
##          snapshot nem entrada morta — o stage faz a ceifa pelo findmnt).
##          O bloco btrfsSubvolumes de era do pacote (se existir) é
##          SUBSTITUÍDO, nunca duplicado (YAML: duas chaves de topo = a
##          última cala a primeira).
##       b) idioma pt_BR.UTF-8 é o de fábrica (E31 — o locale.conf do live
##          PRÉ-SELECIONA o módulo locale) e o TECLADO ABNT2 é o default:
##          o módulo keyboard do Calamares pré-seleciona pelo layout que o
##          localed/X11 do LIVE reporta (Config::detectCurrentKeyboardLayout
##          → X11Layout do 00-keyboard.conf) — o live nasce br; o KEYMAP do
##          vconsole do live (overlay: airootfs/etc/vconsole.conf) veste o
##          tty. O SELETOR INTERATIVO segue intacto: quem tem outro teclado
##          escolhe na tela e o módulo reescreve os dois arquivos no alvo.
CC="${CC:-/etc/calamares}"
if [[ -f "$CC/modules/partition.conf" ]]; then
    if grep -q '^btrfsSubvolumes:' "$CC/modules/partition.conf"; then
        # o bloco de era (da chave até a próxima chave de topo) sai inteiro
        awk '/^btrfsSubvolumes:/{skip=1; next} skip && /^[A-Za-z]/{skip=0} !skip' \
            "$CC/modules/partition.conf" > "$CC/modules/partition.conf.e42" \
            && cat "$CC/modules/partition.conf.e42" > "$CC/modules/partition.conf" \
            && rm -f "$CC/modules/partition.conf.e42"
        echo "E42: bloco btrfsSubvolumes de era substituído pelo layout nomeado da casa"
    fi
    if ! grep -q '^btrfsSubvolumes:' "$CC/modules/partition.conf"; then
        cat >> "$CC/modules/partition.conf" <<'EOSV'

# ELITE E42 (v157): o layout btrfs nomeado da casa — @ (raiz), @home, @log,
# @pkg e @snapshots (o snapper + grub-btrfsd do primeiro boot moram no
# @snapshots; o snap-pac fecha o par pré/pós-pacman).
btrfsSubvolumes:
    - mountPoint: /
      subvolume: "@"
    - mountPoint: /home
      subvolume: "@home"
    - mountPoint: /var/log
      subvolume: "@log"
    - mountPoint: /var/cache/pacman/pkg
      subvolume: "@pkg"
    - mountPoint: /.snapshots
      subvolume: "@snapshots"
EOSV
        echo "E42: layout btrfs @ @home @log @pkg @snapshots no partition.conf (o Calamares cria os subvolumes)"
    fi
fi
# o teclado ABNT2 do LIVE (a pré-seleção do módulo keyboard passa pelo
# localed → X11Layout deste arquivo; o módulo reescreve no alvo pela escolha)
if [[ ! -f /etc/X11/xorg.conf.d/00-keyboard.conf ]]; then
    mkdir -p /etc/X11/xorg.conf.d
    cat > /etc/X11/xorg.conf.d/00-keyboard.conf <<'EOKB'
# ELITE E42 (v157) — o teclado ABNT2 é o default do LIVE e a PRÉ-SELEÇÃO do
# Calamares (o módulo keyboard reescreve este arquivo no alvo pela escolha
# interativa — o seletor segue intacto).
Section "InputClass"
    Identifier "system-keyboard"
    MatchIsKeyboard "on"
    Option "XkbLayout" "br"
    Option "XkbModel" "abnt2"
EndSection
EOKB
    echo "E42: 00-keyboard.conf do live nasce br/abnt2 (a pré-seleção do Calamares)"
elif grep -q 'XkbLayout" "us"' /etc/X11/xorg.conf.d/00-keyboard.conf; then
    sed -i 's|XkbLayout" "us"|XkbLayout" "br"|' /etc/X11/xorg.conf.d/00-keyboard.conf
    echo "E42: 00-keyboard.conf do live veste br (era us)"
fi

## [E45] v159 — O CALAMARES INTERATIVO E CONECTADO (a bancada da v159:
##      TODAS as escolhas são do dono — idioma, localização, TECLADO
##      (US/ANSI, ABNT2, qualquer outro), particionamento (auto ou
##      manual) e filesystem (btrfs OU ext4) — a casa só SUGERE o
##      primeiro passo e garante que NADA bloqueia o offline. Os patches
##      são guardados (arquivo/chave ausente = aviso e segue — o
##      archcraft-installer de upstream muda, o customize não morre).
##   a) locale.conf: a SUGESTÃO inicial é pt_BR/America/Sao_Paulo (a
##      tela continua 100% editável — o dono de teclado US escolle us e
##      a escolha DELE propaga para o vconsole.conf e o labwc do alvo
##      pelo módulo keyboard/elite-tune 2f de sempre);
##   b) welcome.conf: a checagem de internet é INFORMATIVA (não
##      bloqueante — a instalação é 100% offline: o driver dkms vem
##      pré-compilado na ISO e o cache do pacman é o [elite-local]);
##   c) partition.conf: btrfs (default, com os subvolumes nomeados do
##      E42) E ext4 no seletor; SEM partição de swap no automático (o
##      zram da casa é o swap — a E151 de sempre; quem quer swap na mão
##      tem o particionamento manual).
if [[ -f "$CC/modules/locale.conf" ]]; then
    _e45_loc=0
    grep -q '^lang: pt_BR.UTF-8' "$CC/modules/locale.conf" || { sed -i 's|^lang:.*|lang: pt_BR.UTF-8|' "$CC/modules/locale.conf" && _e45_loc=$((_e45_loc+1)); }
    grep -q '^timezone: America/Sao_Paulo' "$CC/modules/locale.conf" || { sed -i 's|^timezone:.*|timezone: America/Sao_Paulo|' "$CC/modules/locale.conf" && _e45_loc=$((_e45_loc+1)); }
    (( _e45_loc > 0 )) && echo "E45: locale.conf sugere pt_BR/America_Sao_Paulo (a tela segue editável — a escolha é do dono)"
else
    echo "E45 AVISO: locale.conf do Calamares ausente (upstream mudou?) — a sugestão fica para o locale do live" >&2
fi
if [[ -f "$CC/modules/welcome.conf" ]]; then
    # a checagem de internet NÃO bloqueia (required: false no bloco
    # internet/internetChecks do upstream — o guard é o grep da chave)
    if grep -qE '^\s*(required|internetrequired):' "$CC/modules/welcome.conf"; then
        sed -i -E 's|^(\s*)(required|internetrequired):.*|\1required: false|' "$CC/modules/welcome.conf"
        echo "E45: welcome.conf — checagem de internet INFORMATIVA (a instalação é offline-first)"
    fi
else
    echo "E45 AVISO: welcome.conf do Calamares ausente (upstream mudou?) — segue o default" >&2
fi
if [[ -f "$CC/modules/partition.conf" ]]; then
    # os filesystems do seletor: btrfs (default) + ext4 (a escolha limpa)
    if grep -q '^availableFileSystems:' "$CC/modules/partition.conf"; then
        sed -i 's|^availableFileSystems:.*|availableFileSystems: [ "btrfs", "ext4" ]|' "$CC/modules/partition.conf"
    else
        printf '%s\n' 'availableFileSystems: [ "btrfs", "ext4" ]' >> "$CC/modules/partition.conf"
    fi
    # o default é o btrfs de sempre (o layout nomeado do E42 mora nele)
    if grep -q '^defaultFileSystemType:' "$CC/modules/partition.conf"; then
        sed -i 's|^defaultFileSystemType:.*|defaultFileSystemType:  btrfs|' "$CC/modules/partition.conf"
    fi
    # SEM partição de swap no automático (o zram é o swap da casa)
    if grep -q '^userSwapChoice:' "$CC/modules/partition.conf"; then
        sed -i 's|^userSwapChoice:.*|userSwapChoice: none|' "$CC/modules/partition.conf"
    fi
    grep -q '^availableFileSystems: \[ "btrfs", "ext4" \]' "$CC/modules/partition.conf" \
        && echo "E45: partition.conf — btrfs (default, subvolumes do E42) + ext4 no seletor; swap é do zram (o automático não gasta partição)"
else
    echo "E45 AVISO: partition.conf do Calamares ausente (upstream mudou?) — o E42 de era segue vestindo" >&2
fi
unset _e45_loc

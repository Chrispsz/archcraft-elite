#!/usr/bin/env bash
# ═══════════════════════════════════════════════════════════════════════════
# iso-secureboot-hook.sh — A ASSINATURA DA ISO LIVE (F16 · 1.0-135)
# ═══════════════════════════════════════════════════════════════════════════
# RODA DENTRO do mkarchcraftiso (injetado pelo apply-overlay.sh entre o
# _build_iso_base e o _build_iso_image — a FAT efiboot.img e o isofs_dir
# estão POPULADOS e o xorriso ainda não rodou). A cadeia que ele monta:
#
#   firmware (Secure Boot de fábrica) ─✓ Microsoft UEFI CA
#     └─ EFI/BOOT/BOOTX64.EFI  = shim do Ubuntu (assinado pela Microsoft,
#        pinado por sha256 — Política A; verificado no gate abaixo)
#          ├─ falha ao verificar grubx64.efi (1º boot, chave ainda não
#          │  matriculada) → LANAÇA O MokManager AUTOMATICAMENTE (o
#          │  shim.c do rhboot: init_grub → SECURITY_VIOLATION →
#          │  start_image(MOK_MANAGER) → RETENTA o second stage NO
#          │  MESMO boot) → o dono matricula \EFI\BOOT\elite.cer UMA vez
#          │  ("Enroll key from disk" → Enroll key → reboot) — é a
#          │  "confirmação única do MokManager no primeiro boot"
#          ├─ EFI/BOOT/grubx64.efi  = o GRUB standalone do mkarchcraftiso
#          │  ASSINADO com a chave efêmera do build (shim_lock ATIVO: o
#          │  sed do apply-overlay tirou o --disable-shim-lock da
#          │  invocação x64)
#          │    └─ vmlinuz-linux-cachyos-bore (ISO9660) ASSINADO — o
#          │       GRUB verifica o kernel pelo protocolo do shim
#          └─ EFI/BOOT/mmx64.efi   = MokManager (assinado pela Canonical —
#             a chave embutida no shim o aceita; o pareamento vem do
#             MESMO .deb pinado)
#
#   SEM fbx64.efi NA MÍDIA (lei do desenho): em caminho removível
#   (\EFI\BOOT\BOOTX64.EFI) o shim vê o fallback AUSENTE e carrega o
#   second stage DIRETO (should_use_fallback → use_fb=0 no shim.c) — o
#   pendrive nunca tenta "reinstalar a si mesmo" na NVRAM.
#
# A CHAVE É EFÊMERA POR BUILD (openssl no .ci/build.sh): o certificado
# público VIAJA na mídia (EFI/BOOT/elite.cer) para a matrícula MOK —
# cada ISO nova traz chave nova (uma matrícula por mídia baixada; sem
# chave privada em repo público, a lei da casa).
#
# Args (do escopo do mkarchcraftiso): work_dir isofs_dir install_dir arch
# Env: ELITE_SECUREBOOT_STAGE (o palco com shim/mmx64/chaves preparado
#      pelo build.sh; hook sem palco = no-op honesto — a ISO segue
#      bootável em SB-off exatamente como sempre).
# ═══════════════════════════════════════════════════════════════════════════
set -euo pipefail

WORK="${1:?work_dir}"; ISOFS="${2:?isofs_dir}"; INSTALL_DIR="${3:?install_dir}"; ARCH="${4:?arch}"
STAGE="${ELITE_SECUREBOOT_STAGE:-}"
[ -n "$STAGE" ] && [ -d "$STAGE" ] || { echo "SB-HOOK: palco ausente — pulando (ISO sem cadeia Secure Boot)"; exit 0; }
[ "$ARCH" = "x86_64" ] || { echo "SB-HOOK: arquitetura $ARCH fora da cadeia x64 — pulando"; exit 0; }

SHIM="$STAGE/shimx64.efi"; MM="$STAGE/mmx64.efi"
KEY="$STAGE/DB.key"; CRT="$STAGE/DB.crt"; DER="$STAGE/DB.der"
for f in "$SHIM" "$MM" "$KEY" "$CRT" "$DER"; do
    [ -s "$f" ] || { echo "ELITE-FAIL: palco SB incompleto ($f ausente) — o build.sh prepara o palco ANTES do mkarchcraftiso" >&2; exit 1; }
done

command -v sbsign >/dev/null 2>&1 || { echo "ELITE-FAIL: sbsign ausente (instale sbsigntools no container de build)" >&2; exit 1; }
command -v sbverify >/dev/null 2>&1 || { echo "ELITE-FAIL: sbverify ausente (sbsigntools)" >&2; exit 1; }

say() { echo -e "\033[1;32m==>\033[0m SB-HOOK: $1"; }
die() { echo "ELITE-FAIL: $1" >&2; exit 1; }

EFIBOOTIMG="${WORK}/efiboot.img"
[ -s "$EFIBOOTIMG" ] || die "efiboot.img ausente no work_dir (o bootmode uefi.grub rodou?)"

# ── 1. O GATE DO SHIM (a prova antes de qualquer uso): o binário tem
#        que ter assinatura EMISSIDA pela Microsoft (UEFI CA) — um shim
#        corrompido/sem assinatura mataria o boot em TODA placa com
#        Secure Boot de fábrica. O --lista o issuer no papel.
_shim_issuers="$(sbverify --list "$SHIM" 2>&1 || true)"
# o here-string é o juízo do SC2337 (o shellcheck novo do Canal nomeou a
# corrida do grep -q sob pipefail — a entrada NÃO-PIPE veste de uma vez)
grep -q 'Microsoft' <<<"$_shim_issuers" \
    || die "o shim pinado NÃO tem assinatura Microsoft (issuer listado: $(echo "$_shim_issuers" | tr '\n' ' ' | head -c 200)) — a mídia não bootaria com Secure Boot de fábrica"
say "shim com assinatura Microsoft verificada (sbverify --list)"

# ── 2. O GRUB STANDALONE ASSINADO (o original do grub-mkstandalone é
#        assinado em CÓPIA — o de ${WORK} fica intocado para re-runs)
GRUB_SIGNED="$STAGE/grubx64.efi.signed"
rm -f "$GRUB_SIGNED"
sbsign --key "$KEY" --cert "$CRT" --output "$GRUB_SIGNED" "${WORK}/BOOTX64.EFI" \
    || die "falhou assinar o GRUB standalone (${WORK}/BOOTX64.EFI)"
sbverify --cert "$CRT" "$GRUB_SIGNED" >/dev/null 2>&1 \
    || die "o GRUB assinado não verifica contra o certificado do build"
say "GRUB standalone assinado com a chave efêmera do build"

# ── 3. OS KERNELS DA ISO9660 ASSINADOS IN PLACE (o GRUB lê o kernel do
#        volume ISO pelo loopback e verifica via shim_lock; o arquivo do
#        pacstrap_dir NÃO é tocado — só a cópia que viaja na mídia)
_nk=0
for k in "${ISOFS}/${INSTALL_DIR}/boot/${ARCH}"/vmlinuz-*; do
    [ -f "$k" ] || continue
    if sbverify --cert "$CRT" "$k" >/dev/null 2>&1; then
        say "kernel já assinado (re-run): ${k##*/}"
    else
        _tmp="${k}.elite-sbsign"
        rm -f "$_tmp"
        sbsign --key "$KEY" --cert "$CRT" --output "$_tmp" "$k" \
            || die "falhou assinar $k"
        sbverify --cert "$CRT" "$_tmp" >/dev/null 2>&1 \
            || die "o kernel assinado não verifica: $k"
        mv -f "$_tmp" "$k"
        say "kernel assinado: ${k##*/}"
    fi
    _nk=$((_nk+1))
done
[ "$_nk" -gt 0 ] || die "nenhum vmlinuz-* em ${ISOFS}/${INSTALL_DIR}/boot/${ARCH} — o bootmode grub esperava os kernels na ISO9660"

# ── 4. A DISPOSIÇÃO NO ESP (FAT do El Torito/USB) e na ISO9660:
#        BOOTX64.EFI = shim · grubx64.efi = GRUB assinado · mmx64.efi =
#        MokManager · elite.cer = o certificado para a matrícula MOK
#        (DER). NADA de fbx64.efi (a lei do caminho removível).
mcopy -o -i "$EFIBOOTIMG" "$SHIM"      '::/EFI/BOOT/BOOTX64.EFI'  || die "mcopy do shim na FAT"
mcopy -o -i "$EFIBOOTIMG" "$GRUB_SIGNED" '::/EFI/BOOT/grubx64.efi' || die "mcopy do grub assinado na FAT"
mcopy -o -i "$EFIBOOTIMG" "$MM"        '::/EFI/BOOT/mmx64.efi'    || die "mcopy do MokManager na FAT"
mcopy -o -i "$EFIBOOTIMG" "$DER"       '::/EFI/BOOT/elite.cer'    || die "mcopy do certificado na FAT"
install -d -m 0755 "${ISOFS}/EFI/BOOT"
install -m 0644 "$SHIM"        "${ISOFS}/EFI/BOOT/BOOTX64.EFI"  || die "install do shim no isofs"
install -m 0644 "$GRUB_SIGNED" "${ISOFS}/EFI/BOOT/grubx64.efi"  || die "install do grub assinado no isofs"
install -m 0644 "$MM"          "${ISOFS}/EFI/BOOT/mmx64.efi"    || die "install do MokManager no isofs"
install -m 0644 "$DER"         "${ISOFS}/EFI/BOOT/elite.cer"    || die "install do certificado no isofs"
say "cadeia disposta no ESP (FAT) e na ISO9660: shim → grub assinado → mmx64 + elite.cer"

# ── 5. O GATE FINAL (a prova cruza: os 4 nomes presentes, o fallback
#        AUSENTE — em AMBOS os endereços; um fbx64.efi na mídia mudaria
#        o comportamento do shim em caminho removível)
_fat_ls="$(mdir -i "$EFIBOOTIMG" ::/EFI/BOOT 2>/dev/null || true)"
for _n in BOOTX64.EFI grubx64.efi mmx64.efi elite.cer; do
    grep -qi "$_n" <<<"$_fat_ls" || die "a FAT não lista $_n em ::/EFI/BOOT (a cadeia ficou manca)"
done
if grep -qi 'fbx64' <<<"$_fat_ls"; then die "fbx64.efi PRESENTE na FAT — a lei da mídia removível (use_fb=0) exige a ausência dele"; fi
for _n in BOOTX64.EFI grubx64.efi mmx64.efi elite.cer; do
    [ -s "${ISOFS}/EFI/BOOT/$_n" ] || die "o isofs não tem EFI/BOOT/$_n"
done
if compgen -G "${ISOFS}/EFI/BOOT/fbx64.efi" >/dev/null; then die "fbx64.efi PRESENTE no isofs — a lei da mídia removível exige a ausência"; fi
sbverify --cert "$CRT" "${ISOFS}/EFI/BOOT/grubx64.efi" >/dev/null 2>&1 \
    || die "o grubx64.efi do isofs não verifica (a cópia não é a assinada?)"
say "gate final verde: 4 arquivos presentes, fbx64.efi ausente, assinaturas verificadas"
echo "SB-HOOK: a ISO Live nasce com cadeia Secure Boot (shim Microsoft → MOK único no 1º boot — F16)"

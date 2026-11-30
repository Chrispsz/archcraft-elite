# SKILL · ISO e Pacotes (reconciliação packages.add × remove × customize)

> A lição E75.1 e o cinto do preflight: o makepkg confere `depends=`
> contra o AMBIENTE DE BUILD; a ISO e o rig precisam da MESMA verdade.
> Nenhuma mudança de pacote toca um lado só.

## Os quatro lados que andam juntos

1. **`elite/packages.add`** — o que a ISO ganha (e o pacstrap resolve).
2. **`elite/packages.remove`** — o que o upstream perde (comentado no
   `packages.x86_64` do profile).
3. **`elite/fragments/elite-customize.sh`** — units habilitadas/mascaradas
   e varreduras `-Rns` de fallback no chroot final.
4. **`.ci/build.sh`** — o `depends=` do `elite-system` E o **cinto do
   preflight** (os dois ramos, PACKAGES_ONLY e ISO: o pacote citado em
   `depends=` precisa estar instalado no container ANTES do makepkg).

## Regras

- **Zero esquizofrenia add∩remove**: nenhum nome pode morar nas duas
  listas ao mesmo tempo. Toda reversão edita as duas + o customize no
  MESMO commit (a FORMA FINAL §4 manda: `ufw`/`gufw`/`cups`/`cups-filters`
  saem do remove, entram no add com `system-config-printer`, `simple-scan`
  e `sane-airscan`, e o customize habilita `ufw.service` + `cups.socket`).
- **depends= de repo oficial** ([extra]/[cachyos]) resolve no rig E no
  container; depends= de AUR/produção própria (`connman-gtk`) precisa
  nascer do build de fonte pinada (commit vendado) e ser `pacman -U`-ado
  no container antes do makepkg do `elite-system`.
- **Remoção nunca é forçada em runtime**: o `-Rns` do customize falha
  seguro se algo depender; rigs vivos CONSERVAM o que o dono abriu
  (a higiene da casa nunca desinstala por conta própria).
- AUR-ONLY que o rig nunca recebeu = promessa quebrada: ou o build pari
  o pacote (`[elite-local]` como asset do canal) ou o item sai do papel.
- Grupo do upstream comentado no remove = membros removidos (expansão
  ancorada `grep -qx`); grafia REAL do upstream é a que se veda
  (`network-manager-sstp`, não a intuitiva).

## Padrões prontos

- Pacote da comunidade em repo → `depends=` do `elite-system` + linha no
  `packages.add` (ISO) + cinto do preflight nos DOIS ramos.
- Pacote AUR essencial → fonte pinada (tarball de commit imutável,
  sha256) + build no canal + `pacman -U` no container + asset no
  `[elite-local]` (a MESMA dose entrega ao rig).
- ISO nasce pelo pacstrap `file://`; rig viste pela dose (mesma
  transação do `elite-system`).

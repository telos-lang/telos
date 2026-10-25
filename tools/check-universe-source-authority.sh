#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
legacy_root="${repo_root}/phalcom-core/core"
legacy_name="universe"
legacy_tree="${legacy_root}/${legacy_name}"

if [[ -e "${legacy_tree}" ]]; then
  printf 'retired Universe source tree exists: %s\n' "${legacy_tree#"${repo_root}/"}" >&2
  exit 1
fi

set +e
matches="$(rg -n --hidden --fixed-strings "phalcom-core/core/${legacy_name}" \
  --glob '*.rs' \
  --glob 'Cargo.toml' \
  --glob '*.sh' \
  --glob '*.yml' \
  --glob '*.yaml' \
  --glob '!tools/check-universe-source-authority.sh' \
  --glob '!.git/**' \
  "${repo_root}")"
search_status=$?
set -e

case "${search_status}" in
  0)
    printf 'active source/build/CI references to the retired Universe tree remain:\n%s\n' "${matches}" >&2
    exit 1
    ;;
  1)
    ;;
  *)
    printf 'failed to scan active source/build/CI files for retired Universe references:\n%s\n' "${matches}" >&2
    exit "${search_status}"
    ;;
esac

printf 'canonical Universe source authority is packages/universe/src; no retired tree or active references found.\n'

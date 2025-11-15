#!/bin/bash

[[ -z "$CARGO" ]] && CARGO=cargo

set -euo pipefail
cd "$(dirname "$0")/.."

"$CARGO" +nightly fmt --all --check

json="$(cargo metadata --format-version 1 --no-deps)"

for pkg in $(jq -r '.packages | keys | join("\n")' <<<"$json"); do
  pj="$(jq ".packages[$pkg]" <<<"$json")"

  manifest="$(jq -r '.manifest_path' <<<"$pj")"

  for tgt in $(jq -r '.targets | keys | join("\n")' <<<"$pj"); do
    tj="$(jq ".targets[$tgt]" <<<"$pj")"

    name="$(jq -r '.name' <<<"$tj")"
    kinds="$(jq -r '.kind | join("/")' <<<"$tj")"
    types="$(jq -r '.crate_types | join("/")' <<<"$tj")"

    # Not sure why lib is like that but I don't make the rules
    case "$kinds" in
      bin) kind=bin ;;
      custom-build) continue ;;
      "$types") kind=lib ;;
      *) kind="$kinds"
    esac

    [[ -t 1 ]] && echo -n $'\x1b[1m'
    echo "==> $name ($kind)"
    [[ -t 1 ]] && echo -n $'\x1b[m'

    case "$kind" in
      */*|*lib|proc-macro) flags=(--lib) ;;
      *) flags=(--"$kind" "$name") ;;
    esac

    flags+=(--manifest-path "$manifest" --all-features)

    "$CARGO" clippy "${flags[@]}" --no-deps
    "$CARGO" doc "${flags[@]}" --no-deps
    "$CARGO" build "${flags[@]}"
    [[ "$kind" == test ]] || "$CARGO" test "${flags[@]}"
  done
done

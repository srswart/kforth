#!/bin/sh
# Stage in the build environment, then run 'check' in the clean deployment image.
set -eu
case "$1" in
prepare)
    kit=$(realpath "$2")
    dest=$(realpath -m "$3")
    mkdir -p "$dest"
    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    cd "$work"
    case $(uname -m) in
        aarch64) target=arm64-linux-direct ;;
        x86_64) target=x86_64-linux-direct ;;
        *) exit 2 ;;
    esac
    python3 "$kit/install.py" --offline --verify-linux-direct --prefix "$work/tools"
    compiler="$work/tools/bin/kforth"
    cp "$compiler" "$dest/kforth"
    for example in math buffer; do
        exe=$("$compiler" build "$kit/$example.kf" --target "$target")
        cp "$exe" "$dest/$example"
    done
    exe=$("$compiler" build --project "$kit/examples/library" --target "$target")
    cp "$exe" "$dest/project"
    python3 "$kit/install.py" --uninstall --prefix "$work/tools"
    ;;
check)
    cd "$2"
    uname -m
    uname -r
    getconf GNU_LIBC_VERSION
    cat /etc/debian_version
    env -i PATH= ./kforth --version
    for example in math buffer project; do
        case "$example" in
            math) expected=49 ;;
            buffer) expected=42 ;;
            project) expected=20 ;;
        esac
        env -i PATH= "./$example" >actual 2>diagnostic
        printf '%s\n' "$expected" | cmp - actual
        test ! -s diagnostic
        sha256sum "$example"
        cat actual
    done
    ;;
*) echo "usage: $0 prepare KIT OUT | check OUT" >&2; exit 2 ;;
esac

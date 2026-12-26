#!/bin/sh
# On musl the host build scripts need dynamic loading for bindgen's libclang.
# With cargo --target only the target crates get an explicit --target.
case " $* " in
    *' --target '*|*' --target='*|*' -vV '*) exec "$@" ;;
    *) exec "$@" -Ctarget-feature=-crt-static ;;
esac

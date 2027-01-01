#!/bin/bash
args=()
for a in "$@"; do
 case "$a" in -lgcc_eh|-lgcc|-lgcc_s) ;; *) args+=("$a");; esac
done
exec x86_64-w64-mingw32-gcc "${args[@]}" -Wl,-Bstatic -lunwind -Wl,-Bdynamic

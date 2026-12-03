#!/bin/sh
set -eu

if [ "$#" -lt 1 ]; then
    echo "usage: overlap.sh <skills-dir...>" >&2
    exit 2
fi

for dir in "$@"; do
    if [ ! -e "$dir" ]; then
        echo "error: path does not exist: $dir" >&2
        exit 2
    fi
done

filelist=$(mktemp)
trap 'rm -f "$filelist"' EXIT

for dir in "$@"; do
    find "$dir" -type f -name "SKILL.md" | sort >> "$filelist"
done

count=$(wc -l < "$filelist" | tr -d ' ')
if [ "$count" -lt 2 ]; then
    exit 0
fi

awk '
function clean(s) {
    gsub(/^["'"'"'\"]+|["'"'"'\"]+$/, "", s)
    return s
}
FILENAME == ARGV[1] {
    files[++n] = $0
    next
}
END {
    found = 0
    for (i = 1; i <= n; i++) {
        f = files[i]
        in_fm = 0
        ln = 0
        name_val[i] = ""
        desc_val[i] = ""
        name_ln[i] = 1
        desc_ln[i] = 1
        while ((getline line < f) > 0) {
            ln++
            sub(/\r$/, "", line)
            if (ln == 1 && line == "---") {
                in_fm = 1
                continue
            }
            if (in_fm == 1 && line == "---") {
                in_fm = 0
                break
            }
            if (in_fm == 1) {
                if (line ~ /^name:[ \t]*/) {
                    v = line
                    sub(/^name:[ \t]*/, "", v)
                    name_val[i] = clean(v)
                    name_ln[i] = ln
                } else if (line ~ /^description:[ \t]*/) {
                    v = line
                    sub(/^description:[ \t]*/, "", v)
                    desc_val[i] = clean(v)
                    desc_ln[i] = ln
                }
            }
        }
        close(f)
    }
    for (i = 1; i <= n; i++) {
        for (j = i + 1; j <= n; j++) {
            if (name_val[i] != "" && name_val[i] == name_val[j] && files[i] != files[j]) {
                printf "%s:%d: SK025-R04 duplicate skill name %s also in %s:%d\n", files[i], name_ln[i], name_val[i], files[j], name_ln[j]
                found = 1
            }
            wa_count = split(tolower(desc_val[i]), wa, /[^a-z0-9]+/)
            wb_count = split(tolower(desc_val[j]), wb, /[^a-z0-9]+/)
            delete seta
            delete setb
             delete union_set
            inter = 0
            uni = 0
            for (k = 1; k <= wa_count; k++) {
                w = wa[k]
                if (length(w) > 2 && w != "the" && w != "and" && w != "for" && w != "with") {
                    seta[w] = 1
                    union_set[w] = 1
                }
            }
            for (k = 1; k <= wb_count; k++) {
                w = wb[k]
                if (length(w) > 2 && w != "the" && w != "and" && w != "for" && w != "with") {
                    setb[w] = 1
                    union_set[w] = 1
                }
            }
            for (w in union_set) {
                uni++
                if ((w in seta) && (w in setb)) {
                    inter++
                }
            }
            if (uni > 0 && (inter / uni) >= 0.6) {
                printf "%s:%d: SK025-R01 overlapping description (score %.2f) with %s:%d\n", files[i], desc_ln[i], inter / uni, files[j], desc_ln[j]
                found = 1
            }
        }
    }
    if (found == 1) {
        exit 1
    }
    exit 0
}
' "$filelist"

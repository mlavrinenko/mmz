#!/usr/bin/env bash
# Publish the Markdown copies beside tola's HTML, not in the repo Markdown tree.
set -eo pipefail

www="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# Other arms of `just check` can replace generated/ while typlite reads it.
if [ -z "$MMZ_GENERATED_LOCK" ]; then
  exec 9>"$www/../target/www-generated.lock"
  flock 9
fi

manifest="$www/generated/site-pages.json"
out="$www/public$(jq -r '.prefix' "$manifest")"
body="$(mktemp)"
trap 'rm -f "$body"' EXIT

# The manifest and u() use the same routes. Require a built page at every one
# before publishing an index that points agents at its Markdown copy.
jq -r '.pages | keys_unsorted[]' "$manifest" | while IFS= read -r route; do
  stem="${route#/}"
  stem="${stem%/}"
  src="$www/content/${stem:-index}.typ"
  dest="$out${route}index.md"
  if [ ! -s "$out${route}index.html" ]; then
    echo "generate-md.sh: no HTML for $route; run tola build first" >&2
    exit 1
  fi
  typlite --root "$www" --input markdown=1 "$src" "$body"
  # Like docs/generate-md.sh, restore the title typlite cannot emit as `#`.
  sed -E '1s|^<h1>([^<>]*)</h1>$|# \1|' "$body" >"$dest"
  # typlite can silently fall back to HTML, e.g. for multi-paragraph cells.
  awk -v page="$src" '
    NR == 1 && !/^# / { bad = 1 }
    /^```/ { fence = !fence; next }
    !fence && /<\/?(h[1-6]|table|tr|td|div|span|dl|ul|ol|figure|section)[ >]/ {
      printf "%s:%d: unexpected HTML: %.100s\n", page, NR, $0
      bad = 1
    }
    END {
      if (!NR || fence || bad) {
        print "generate-md.sh: invalid Markdown for " page
        exit 1
      }
    }' "$dest" >&2
done

jq -r '
  .url as $url
  | "# \(.pages["/"].title)", "", "> \(.pages["/"].summary)",
    (.groups[] as $group
      | "", "## \($group)", "",
        (.pages | to_entries[] | select(.value.group == $group)
          | if .key == "/" then "- [\(.value.label)](\($url)/index.md)"
            else "- [\(.value.title)](\($url)\(.key)index.md): \(.value.summary)" end))
' "$manifest" >"$out/llms.txt"

#!/bin/sh
set -eu

stop() {
  echo "publish stopped: $*" >&2
  exit 1
}

[ $# -eq 1 ] || stop "usage: sh tools/publish.sh <clone of the public repo>"
[ -d "$1/.git" ] || stop "$1 is not a git checkout"
pub=$(cd "$1" && pwd -P)
cd "$(git rev-parse --show-toplevel)"
[ "$pub" != "$(pwd -P)" ] && [ ! -e "$pub/records/upstream" ] || stop "$pub is not the public repo"
[ -z "$(git -C "$pub" status --porcelain)" ] || stop "$pub has uncommitted changes"

[ "$(git symbolic-ref -q --short HEAD)" = main ] || stop "this checkout is not on main"

list=records/upstream/README.md
names=$(git show "main:$list" | sed -n 's/^\*\*Never published:\*\* *//p' | sed 's/[[:space:]]*$//')
[ -n "$names" ] || stop "no **Never published:** expression in $list on main"
[ "$(printf '%s\n' "$names" | wc -l)" -eq 1 ] || stop "more than one **Never published:** line in $list on main"
status=0
echo | grep -qE -e "$names" || status=$?
[ "$status" -eq 1 ] || stop "the **Never published:** expression is invalid or matches an empty line"

just tools
tool=$PWD/tools/repo/target/own/repo
[ -x "$tool" ] || stop "run it in the main checkout: no built tool at $tool"

work=$(mktemp -d)
copy=$work/copy
mkdir "$copy"
trap 'rm -rf "$work"' EXIT
mark='## Starting a project from this template'
if git -C "$pub" rev-parse -q --verify HEAD >/dev/null; then
  git -C "$pub" show HEAD:README.md >"$work/old" 2>/dev/null || stop "the public repo has no README.md"
  grep -qx "$mark" "$work/old" || stop "the public README has no '$mark' heading"
  step=$(grep -m1 '^1\. \*\*Copy\*\*' "$work/old") || stop "the public README has no step 1"
  sed -n "/^$mark\$/q;p" "$work/old" >"$work/front"
fi

git archive -o "$work/docs.tar" HEAD -- . ':!records' ':!poc' ':!docs/status.md' \
  ':!tools/repo/contracts/*.example.json' ':!tools/repo/contracts/*.cases.tsv'
git archive -o "$work/records.tar" HEAD -- records/README.md records/tasks/README.md \
  records/tasks/m1-design.md records/tasks/m2-first-version.md records/tasks/later.md \
  records/questions/README.md records/requests/README.md records/sessions/README.md \
  docs/status.md 'records/tasks/2026/11/design-[123]-*.md'
tar xf "$work/docs.tar" -C "$copy"
tar xf "$work/records.tar" -C "$copy"
[ ! -f "$pub/LICENSE" ] || cp "$pub/LICENSE" "$copy/LICENSE"
cd "$copy"

if [ -f "$work/front" ]; then
  { cat "$work/front"; sed -n "/^$mark\$/,\$p" README.md; } >"$work/new"
  STEP=$step perl -pe 's/^1\. \*\*Copy\*\*.*/$ENV{STEP}/' "$work/new" >README.md
fi
if [ -f LICENSE ]; then
  settings=docs/conventions/settings.yaml
  grep -q '^    - LICENSE$' $settings || perl -0pi -e 's/^(rootFiles:\n.*?\n  names:\n)/$1    - LICENSE\n/ms' $settings
  grep -q 'allowedUpper: .*LICENSE' $settings || perl -pi -e 's/allowedUpper: \[/allowedUpper: [LICENSE, /' $settings
  grep -q '^    - LICENSE$' $settings && grep -q 'allowedUpper: .*LICENSE' $settings || stop "LICENSE is not in the settings"
fi

perl -ni -e 'print unless m{\]\(upstream/}' records/README.md
perl -pi -e 's/\[done\/\]\(done\/README\.md\)/`done\/`/' records/tasks/README.md records/tasks/m1-design.md
perl -pi -e 's/^parent: .*\n//; s/^from: .*/from: []/' records/tasks/2026/11/design-*.md
perl -pi -e 's/^(- \*\*Source:\*\* the report from ).*?, rows/${1}a project made from the template, rows/' docs/adr/template/tadr-10-*.md
for file in docs/roles/*.md docs/workflow/kinds/*.md; do
  [ "${file##*/}" = README.md ] && continue
  perl -pi -e 's/[ \t]*\(lesson-\d+;[^()]*\)[ \t]*$//' "$file"
  if grep -Hn '(lesson-[0-9]' "$file"; then stop "a lesson tag does not end its line in $file"; fi
done

git init -q -b main
"$tool" lists
git add -A
found=$(
  git ls-files | grep -iE -e "$names" || true
  git ls-files -z | xargs -0 grep -iHnE -e "$names" -- || true
)
[ -z "$found" ] || stop "a name that is never published is in the copy:
$found"

git archive -o "$work/copy.tar" "$(git write-tree)"
cd "$pub"
git rm -rqf --ignore-unmatch . ':!LICENSE'
tar xf "$work/copy.tar"
git add -A

echo "the copy is staged in $pub; commit it, then just check there must give 0 failures"

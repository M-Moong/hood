#!/bin/sh
# 기본(비 e2e) 빌드에 WebDriver 플러그인·권한이 없는지 확인한다. 배포 빌드와 같은 구성이다.
set -eu
cd "$(dirname "$0")/.."

fail() { echo "FAIL: $1" >&2; exit 1; }

cargo tree -p hood --edges normal | grep -q wdio && fail "기본 의존성 그래프에 wdio 크레이트가 있다"
grep -rqi wdio src-tauri/capabilities src-tauri/tauri.conf.json && fail "기본 capability/설정에 wdio가 있다"

pnpm tauri build --debug --no-bundle >/dev/null
bin=target/debug/hood
[ -x "$bin" ] || fail "$bin 없음"
strings "$bin" | grep -qi wdio && fail "기본 빌드 바이너리에 wdio 문자열이 있다"
grep -rqi wdio src-tauri/gen/schemas/capabilities.json && fail "기본 빌드 capability 산출물에 wdio가 있다"

# release 산출물(pnpm tauri build)이 있으면 같이 검사한다. 번들된 .app 바이너리도 포함.
for rbin in target/release/hood target/release/bundle/macos/Hood.app/Contents/MacOS/hood; do
  [ -f "$rbin" ] || continue
  strings "$rbin" | grep -qi wdio && fail "release 산출물 $rbin 에 wdio 문자열이 있다"
  echo "검사함: $rbin"
done

echo "OK: 기본 빌드에 WebDriver 플러그인·권한 없음"

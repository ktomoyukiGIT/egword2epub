#!/bin/bash
# 変換の本体のテスト（脚注・文末注の再現、記録した変換の例など）
set -euo pipefail
cd "$(dirname "$0")"
cargo test -p egword_core

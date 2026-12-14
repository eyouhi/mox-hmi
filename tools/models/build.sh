#!/usr/bin/env bash
# 重新生成 3D 设备的精细 GLB 模型。
# 依赖 sculta CLI 0.4.7：
# cargo install --git https://github.com/wrong-nebula/sculta.git --tag v0.4.7 --locked --force sculta-cli
# 用法：tools/models/build.sh [预览图输出目录]
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
out="$here/../../apps/studio/public/assets/models"
preview="${1:-}"
mkdir -p "$out"

for source in "$here"/*.sculta; do
  name="$(basename "$source" .sculta)"
  args=(eval --strict --scene --out "$out/$name.glb")
  if [ -n "$preview" ]; then
    mkdir -p "$preview"
    args+=(--render "$preview/$name.png" --view iso --size 1100)
  fi
  sculta "${args[@]}" "$source"
done

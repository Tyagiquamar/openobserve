#!/usr/bin/env bash
# Node memory is split by config::memory_budget; new code sizes memory from a quota instead.
set -euo pipefail

allowed=(
  src/config/src/config/memory.rs
  src/ingester/src/memory_breaker.rs
  src/jobs/src/job/mod.rs
  src/main.rs
)

readers=$(git grep -lwE 'limit\.mem_total' -- 'src/*.rs' | grep -vxF -f <(printf '%s\n' "${allowed[@]}") || true)
if [[ -n "$readers" ]]; then
  echo "These files read cfg.limit.mem_total; register a MemoryConsumer and read its quota instead:"
  echo "$readers"
  exit 1
fi

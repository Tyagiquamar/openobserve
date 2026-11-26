// Copyright 2026 OpenObserve Inc.
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

use dotenv_config::EnvConfig;
use serde::Serialize;

use super::{Config, SIZE_IN_MB};
use crate::{meta::cluster, utils::sysinfo};

const MAX_FILE_SIZE_DEFAULT_CAP: usize = 512 * 1024 * 1024;
const MAX_FILE_SIZE_DEFAULT_FLOOR: usize = 32 * 1024 * 1024;

/// Every in-memory cache and queue setting. Env sizes are MB (the result cache entry size is
/// bytes); `check_memory_config` turns each into bytes, file cache sizes for all buckets together.
#[derive(Serialize, EnvConfig, Default)]
pub struct Memory {
    // MB, total data size of memtable in memory
    #[env_config(name = "ZO_MEM_TABLE_MAX_SIZE", default = 0)]
    pub mem_table_max_size: usize,
    #[env_config(
        name = "ZO_MEM_TABLE_BUCKET_NUM",
        default = 0,
        help = "MemTable bucket num, 0 derives it from the memtable budget: ZO_MEM_TABLE_MAX_SIZE / ZO_MAX_FILE_SIZE_IN_MEMORY / 4, between 1 and the cpu num"
    )]
    pub mem_table_bucket_num: usize,
    #[env_config(name = "ZO_MEMORY_CACHE_ENABLED", default = false)]
    pub file_cache_enabled: bool,
    // Memory data cache strategy, default is lru, other value is fifo, time_lru
    #[env_config(name = "ZO_MEMORY_CACHE_STRATEGY", default = "lru")]
    pub file_cache_strategy: String,
    // Memory data cache bucket num, multiple bucket means multiple locker, default is 0
    #[env_config(name = "ZO_MEMORY_CACHE_BUCKET_NUM", default = 0)]
    pub file_cache_bucket_num: usize,
    // MB, default is 50% of system memory
    #[env_config(name = "ZO_MEMORY_CACHE_MAX_SIZE", default = 0)]
    pub file_cache_max_size: usize,
    // MB, will skip the cache when a query need cache great than this value, default is 50% of
    // max_size
    #[env_config(name = "ZO_MEMORY_CACHE_SKIP_SIZE", default = 0)]
    pub file_cache_skip_size: usize,
    // MB, when cache is full will release how many data once time, default is 10% of max_size
    #[env_config(name = "ZO_MEMORY_CACHE_RELEASE_SIZE", default = 0)]
    pub file_cache_release_size: usize,
    #[env_config(name = "ZO_MEMORY_CACHE_GC_SIZE", default = 100)] // MB
    pub file_cache_gc_size: usize,
    #[env_config(name = "ZO_MEMORY_CACHE_GC_INTERVAL", default = 60)] // seconds
    pub file_cache_gc_interval: u64,
    // Days, files with data older than this will not be downloaded into the cache,
    // queries read them directly from object storage. default 0 means no limit
    #[env_config(name = "ZO_MEMORY_CACHE_MAX_AGE_DAYS", default = 0)]
    pub file_cache_max_age_days: i64,
    #[env_config(name = "ZO_MEMORY_CACHE_SKIP_DISK_CHECK", default = false)]
    pub file_cache_skip_disk_check: bool,
    // MB, default is 50% of system memory
    #[env_config(name = "ZO_MEMORY_CACHE_DATAFUSION_MAX_SIZE", default = 0)]
    pub datafusion_pool_size: usize,
    #[env_config(name = "ZO_MEMORY_CACHE_DATAFUSION_MEMORY_POOL", default = "")]
    pub datafusion_pool_type: String,
    #[env_config(
        name = "ZO_DATAFUSION_FILE_STAT_CACHE_MAX_SIZE",
        default = 0, // MB, default is 5% of total memory
        help = "Maximum memory size in MB for the file stat cache. Higher values allow caching more file statistics but increase memory usage."
    )]
    pub datafusion_file_stat_cache_max_size: usize,
    #[env_config(
        name = "ZO_DATAFUSION_STREAMING_AGGS_CACHE_MAX_ENTRIES",
        default = 10000,
        help = "Maximum number of entries in the streaming aggs cache. Higher values increase memory usage but may improve query performance."
    )]
    pub datafusion_streaming_aggs_cache_max_entries: usize,
    #[env_config(
        name = "ZO_INVERTED_INDEX_FOOTER_CACHE_MAX_SIZE",
        default = 0, // MB, default is 5% of total memory
        help = "Maximum memory size in MB for the footer cache. Higher values allow caching more file footers but increase memory usage."
    )]
    pub inverted_index_footer_cache_max_size: usize,
    #[env_config(
        name = "ZO_INVERTED_INDEX_RESULT_CACHE_ENABLED",
        default = false,
        help = "Toggle tantivy result cache."
    )]
    pub inverted_index_result_cache_enabled: bool,
    #[env_config(
        name = "ZO_INVERTED_INDEX_RESULT_CACHE_MAX_ENTRIES",
        default = 10000,
        help = "Maximum number of entries in the inverted index result cache. Higher values increase memory usage but may improve query performance."
    )]
    pub inverted_index_result_cache_max_entries: usize,
    #[env_config(
        name = "ZO_INVERTED_INDEX_RESULT_CACHE_MAX_ENTRY_SIZE",
        default = 20480, // bytes, default is 20KB
        help = "Maximum size of a single entry in the inverted index result cache. Higher values increase memory usage but may improve query performance."
    )]
    pub inverted_index_result_cache_max_entry_size: usize,
    #[env_config(
        name = "ZO_BLOOM_FOOTER_CACHE_MAX_SIZE",
        default = 0, // MB, default is 1% of total memory, clamped to [32, 256] MB
        help = "Maximum memory size in MB for the bloom-filter footer cache. The cache holds the suffix bytes of each `.bf` (footer + tail of body) so subsequent prune calls skip the suffix-range GET. `.bf` body bytes are not cached here — they go through the regular file_data cache."
    )]
    pub bloom_footer_cache_max_size: usize,
    // MB, 0 means 5% of total memory, clamped to [8, 1024] MB
    #[env_config(name = "ZO_METRICS_LABEL_CACHE_MAX_SIZE", default = 0)]
    pub metrics_label_cache_max_size: usize,
    #[env_config(
        name = "ZO_METRICS_BLOCKS_CACHE_MAX_SIZE",
        default = 0,
        help = "Maximum parsed metrics block metadata cache size in MB; zero uses 5% of node memory clamped to 128-4096 MB, a nonzero value below 10 disables the cache, and 10 or more sets an explicit limit."
    )]
    pub metrics_blocks_cache_max_size: usize,
    // Memory budget in MB for the PromQL result cache index. 0 (default)
    // means auto: 1% of total memory, clamped to [32, 256] MB.
    #[env_config(name = "ZO_METRICS_RESULT_CACHE_MAX_SIZE", default = 0)]
    pub metrics_result_cache_max_size: usize,
    #[env_config(
        name = "ZO_MEMORY_QUEUE_MAX_SIZE_MB",
        default = 64,
        help = "Aggregate accounted memory limit in MB across all topics for the in-memory queue backend (ZO_QUEUE_STORE=memory)."
    )]
    pub queue_max_size: usize,
}

pub(crate) fn check_memory_config(cfg: &mut Config) -> Result<(), anyhow::Error> {
    resolve_memory_config(cfg, sysinfo::get_memory_limit())
}

/// Resolves every memory setting against `mem_total` bytes of node memory.
pub(crate) fn resolve_memory_config(
    cfg: &mut Config,
    mem_total: usize,
) -> Result<(), anyhow::Error> {
    cfg.limit.mem_total = mem_total;
    resolve_file_cache(cfg, mem_total)?;
    resolve_datafusion_pool(cfg, mem_total);
    resolve_mem_table(cfg, mem_total);
    resolve_small_caches(cfg);
    resolve_queue(cfg)
}

fn resolve_file_cache(cfg: &mut Config, mem_total: usize) -> Result<(), anyhow::Error> {
    let memory = &mut cfg.memory;
    if memory.file_cache_max_size == 0 {
        if cfg.common.local_mode {
            memory.file_cache_max_size = mem_total / 4; // 25%
        } else {
            memory.file_cache_max_size = mem_total / 2; // 50%
        }
    } else {
        memory.file_cache_max_size *= 1024 * 1024;
    }
    if memory.file_cache_skip_size == 0 {
        memory.file_cache_skip_size = memory.file_cache_max_size / 2;
    } else {
        memory.file_cache_skip_size *= 1024 * 1024;
    }
    if memory.file_cache_release_size == 0 {
        memory.file_cache_release_size = memory.file_cache_max_size / 10;
    } else {
        memory.file_cache_release_size *= 1024 * 1024;
    }
    if memory.file_cache_gc_size == 0 {
        memory.file_cache_gc_size = 100 * 1024 * 1024; // 100 MB
    } else {
        memory.file_cache_gc_size *= 1024 * 1024;
    }
    if memory.file_cache_enabled && memory.file_cache_max_size >= mem_total {
        return Err(anyhow::anyhow!(
            "ZO_MEMORY_CACHE_MAX_SIZE is larger than total memory, please set a smaller value"
        ));
    }
    if memory.file_cache_bucket_num == 0 {
        memory.file_cache_bucket_num = cfg.limit.cpu_num;
    }
    Ok(())
}

fn resolve_datafusion_pool(cfg: &mut Config, mem_total: usize) {
    if cfg.memory.datafusion_pool_size != 0 {
        cfg.memory.datafusion_pool_size *= 1024 * 1024;
        return;
    }
    let local_node_role: Vec<cluster::Role> = cfg
        .common
        .node_role
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect();
    // Only an enabled file cache is refused at node memory or above, so a disabled one can exceed
    // it.
    let beside_file_cache = mem_total.saturating_sub(cfg.memory.file_cache_max_size);
    cfg.memory.datafusion_pool_size = if local_node_role == [cluster::Role::Compactor] {
        mem_total / cfg.limit.file_merge_thread_num
    } else if cfg.common.local_mode {
        beside_file_cache / 2 // 25%
    } else {
        beside_file_cache // 50%
    };
}

fn resolve_mem_table(cfg: &mut Config, mem_total: usize) {
    if cfg.memory.mem_table_max_size == 0 {
        if cfg.common.local_mode {
            cfg.memory.mem_table_max_size = mem_total / 4; // 25%
        } else {
            cfg.memory.mem_table_max_size = mem_total / 2; // 50%
        }
    } else {
        cfg.memory.mem_table_max_size *= 1024 * 1024;
    }
    cfg.limit.max_file_size_in_memory = match cfg.limit.max_file_size_in_memory {
        0 => default_max_file_size(cfg.memory.mem_table_max_size),
        mb => mb * 1024 * 1024,
    };
    cfg.limit.max_file_size_on_disk = match cfg.limit.max_file_size_on_disk {
        0 => default_max_file_size(cfg.memory.mem_table_max_size),
        mb => mb * 1024 * 1024,
    };
    if cfg.memory.mem_table_bucket_num == 0 {
        cfg.memory.mem_table_bucket_num = default_mem_table_bucket_num(
            cfg.memory.mem_table_max_size,
            cfg.limit.max_file_size_in_memory,
            cfg.limit.cpu_num,
        );
    }
}

fn resolve_small_caches(cfg: &mut Config) {
    let mem_total = cfg.limit.mem_total;
    let memory = &mut cfg.memory;
    memory.inverted_index_footer_cache_max_size = auto_or_mb(
        memory.inverted_index_footer_cache_max_size,
        mem_total,
        0.05,
        8,
        1024,
    );
    // Bloom footers are ~7.5 KB per `.bf`, an order of magnitude below tantivy footers.
    memory.bloom_footer_cache_max_size =
        auto_or_mb(memory.bloom_footer_cache_max_size, mem_total, 0.01, 4, 256);
    memory.datafusion_file_stat_cache_max_size = auto_or_mb(
        memory.datafusion_file_stat_cache_max_size,
        mem_total,
        0.05,
        8,
        1024,
    );
    if (1..32).contains(&memory.metrics_result_cache_max_size) {
        log::warn!("ZO_METRICS_RESULT_CACHE_MAX_SIZE raised to the 32 MB minimum");
        memory.metrics_result_cache_max_size = 32;
    }
    // The promql result cache index holds roughly 200 B per entry at this size.
    memory.metrics_result_cache_max_size = auto_or_mb(
        memory.metrics_result_cache_max_size,
        mem_total,
        0.01,
        32,
        256,
    );
    memory.metrics_label_cache_max_size = match memory.metrics_label_cache_max_size {
        0 => (mem_total * 5 / 100).clamp(8 * 1024 * 1024, 1024 * 1024 * 1024),
        mb => mb * SIZE_IN_MB as usize,
    };
    memory.metrics_blocks_cache_max_size =
        metrics_blocks_cache_size(memory.metrics_blocks_cache_max_size, mem_total);
    if memory.inverted_index_result_cache_max_entries == 0 {
        memory.inverted_index_result_cache_max_entries = 10000;
    }
    if memory.inverted_index_result_cache_max_entry_size == 0 {
        memory.inverted_index_result_cache_max_entry_size = 20480;
    }
}

fn resolve_queue(cfg: &mut Config) -> Result<(), anyhow::Error> {
    let mb = match cfg.memory.queue_max_size {
        0 => 64,
        mb => mb,
    };
    cfg.memory.queue_max_size = mb.checked_mul(1024 * 1024).ok_or_else(|| {
        anyhow::anyhow!(
            "ZO_MEMORY_QUEUE_MAX_SIZE_MB is too large: {mb} MB overflows the byte limit."
        )
    })?;
    Ok(())
}

/// `configured` MB in bytes, or 0 → `ratio` of `mem_total` in whole MB clamped to
/// `min_mb..=max_mb`.
fn auto_or_mb(
    configured: usize,
    mem_total: usize,
    ratio: f64,
    min_mb: usize,
    max_mb: usize,
) -> usize {
    let mb = match configured {
        0 => ((mem_total as f64 / SIZE_IN_MB * ratio) as usize).clamp(min_mb, max_mb),
        mb => mb,
    };
    mb * SIZE_IN_MB as usize
}

fn metrics_blocks_cache_size(configured_mb: usize, mem_total: usize) -> usize {
    let mb = match configured_mb {
        0 => (mem_total / SIZE_IN_MB as usize / 20).clamp(128, 4096),
        1..=9 => 0,
        size => size,
    };
    mb.saturating_mul(SIZE_IN_MB as usize)
}

/// A quarter of what the budget holds, so each bucket can keep two full memtables in memory.
fn default_mem_table_bucket_num(
    mem_table_max_size: usize,
    max_file_size_in_memory: usize,
    cpu_num: usize,
) -> usize {
    let by_memory = mem_table_max_size / max_file_size_in_memory.max(1) / 4;
    by_memory.clamp(1, cpu_num.max(1))
}

/// A quarter of the memtable budget in whole MB, clamped to 32..512 MB.
fn default_max_file_size(mem_table_max_size: usize) -> usize {
    let mb = 1024 * 1024;
    (mem_table_max_size / 4 / mb * mb).clamp(MAX_FILE_SIZE_DEFAULT_FLOOR, MAX_FILE_SIZE_DEFAULT_CAP)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: usize = 1024 * 1024;
    const GB: usize = 1024 * MB;

    fn resolved(edit: impl FnOnce(&mut Config), mem_total: usize) -> Config {
        let mut cfg = Config::default();
        cfg.common.node_role = "all".to_string();
        cfg.limit.cpu_num = 8;
        cfg.limit.file_merge_thread_num = 4;
        edit(&mut cfg);
        resolve_memory_config(&mut cfg, mem_total).unwrap();
        cfg
    }

    #[test]
    fn test_every_size_resolves_to_total_bytes() {
        let cfg = resolved(
            |cfg| {
                cfg.memory.file_cache_max_size = 1024;
                cfg.memory.file_cache_release_size = 1024;
                cfg.memory.file_cache_gc_size = 16;
                cfg.memory.file_cache_bucket_num = 4;
                cfg.memory.metrics_blocks_cache_max_size = 64;
                cfg.memory.queue_max_size = 32;
            },
            16 * GB,
        );
        let memory = &cfg.memory;
        assert_eq!(memory.file_cache_max_size, GB);
        assert_eq!(memory.file_cache_release_size, GB);
        assert_eq!(memory.file_cache_gc_size, 16 * MB);
        assert_eq!(memory.file_cache_skip_size, GB / 2);
        assert_eq!(memory.metrics_blocks_cache_max_size, 64 * MB);
        assert_eq!(memory.queue_max_size, 32 * MB);
        assert_eq!(memory.datafusion_pool_size, 15 * GB);
    }

    #[test]
    fn test_defaults_resolve_against_node_memory() {
        let cfg = resolved(|_| {}, 16 * GB);
        let memory = &cfg.memory;
        assert_eq!(memory.file_cache_max_size, 8 * GB);
        assert_eq!(memory.file_cache_release_size, 8 * GB / 10);
        assert_eq!(memory.file_cache_gc_size, 100 * MB);
        assert_eq!(memory.file_cache_bucket_num, 8);
        assert_eq!(memory.datafusion_pool_size, 8 * GB);
        assert_eq!(memory.mem_table_max_size, 8 * GB);
        assert_eq!(memory.inverted_index_footer_cache_max_size, 819 * MB);
        assert_eq!(memory.bloom_footer_cache_max_size, 163 * MB);
        assert_eq!(memory.datafusion_file_stat_cache_max_size, 819 * MB);
        assert_eq!(memory.metrics_result_cache_max_size, 163 * MB);
        assert_eq!(memory.metrics_label_cache_max_size, 16 * GB * 5 / 100);
        assert_eq!(memory.metrics_blocks_cache_max_size, 819 * MB);
        assert_eq!(memory.inverted_index_result_cache_max_entries, 10000);
        assert_eq!(memory.inverted_index_result_cache_max_entry_size, 20480);
        assert_eq!(memory.queue_max_size, 64 * MB);
    }

    #[test]
    fn test_datafusion_pool_does_not_underflow_beside_a_disabled_oversized_file_cache() {
        let cfg = resolved(|cfg| cfg.memory.file_cache_max_size = 32 * 1024, 16 * GB);
        assert_eq!(cfg.memory.datafusion_pool_size, 0);
        let cfg = resolved(
            |cfg| {
                cfg.common.local_mode = true;
                cfg.memory.file_cache_max_size = 32 * 1024;
            },
            16 * GB,
        );
        assert_eq!(cfg.memory.datafusion_pool_size, 0);
    }

    #[test]
    fn test_enabled_file_cache_at_node_memory_is_refused() {
        let mut cfg = Config::default();
        cfg.common.node_role = "all".to_string();
        cfg.memory.file_cache_enabled = true;
        cfg.memory.file_cache_max_size = 16 * 1024;
        assert!(resolve_memory_config(&mut cfg, 16 * GB).is_err());
    }

    #[test]
    fn test_compactor_only_pool_is_split_per_merge_thread() {
        let cfg = resolved(
            |cfg| cfg.common.node_role = "compactor".to_string(),
            16 * GB,
        );
        assert_eq!(cfg.memory.datafusion_pool_size, 4 * GB);
    }

    #[test]
    fn test_queue_size_falls_back_to_64_mb_and_rejects_overflow() {
        let cfg = resolved(|cfg| cfg.memory.queue_max_size = 0, 16 * GB);
        assert_eq!(cfg.memory.queue_max_size, 64 * MB);
        let mut cfg = Config::default();
        cfg.common.node_role = "all".to_string();
        cfg.memory.queue_max_size = usize::MAX;
        assert!(resolve_memory_config(&mut cfg, 16 * GB).is_err());
    }

    #[test]
    fn test_metrics_result_cache_is_raised_to_32_mb() {
        let cfg = resolved(|cfg| cfg.memory.metrics_result_cache_max_size = 10, 16 * GB);
        assert_eq!(cfg.memory.metrics_result_cache_max_size, 32 * MB);
    }

    #[test]
    fn test_metrics_blocks_cache_auto_budget_preserves_explicit_limits() {
        assert_eq!(metrics_blocks_cache_size(0, 2 * GB), 128 * MB);
        assert_eq!(metrics_blocks_cache_size(0, 4 * GB), 204 * MB);
        assert_eq!(metrics_blocks_cache_size(0, 48 * GB), 2457 * MB);
        assert_eq!(metrics_blocks_cache_size(0, 80 * GB), 4096 * MB);
        assert_eq!(metrics_blocks_cache_size(0, 128 * GB), 4096 * MB);
        assert_eq!(metrics_blocks_cache_size(1, 48 * GB), 0);
        assert_eq!(metrics_blocks_cache_size(9, 48 * GB), 0);
        assert_eq!(metrics_blocks_cache_size(10, 48 * GB), 10 * MB);
        assert_eq!(metrics_blocks_cache_size(2048, 48 * GB), 2048 * MB);
    }

    #[test]
    fn test_default_mem_table_bucket_num() {
        assert_eq!(default_mem_table_bucket_num(32 * GB, 512 * MB, 64), 16);
        assert_eq!(default_mem_table_bucket_num(32 * GB, 512 * MB, 8), 8);
        assert_eq!(default_mem_table_bucket_num(4 * GB, 512 * MB, 28), 2);
        assert_eq!(default_mem_table_bucket_num(2 * GB, 512 * MB, 28), 1);
        assert_eq!(default_mem_table_bucket_num(4 * GB, 128 * MB, 28), 8);
        assert_eq!(default_mem_table_bucket_num(512 * MB, 512 * MB, 28), 1);
        assert_eq!(default_mem_table_bucket_num(0, 512 * MB, 28), 1);
        assert_eq!(default_mem_table_bucket_num(32 * GB, 0, 28), 28);
        assert_eq!(default_mem_table_bucket_num(32 * GB, 512 * MB, 0), 1);
    }

    #[test]
    fn test_default_max_file_size() {
        assert_eq!(default_max_file_size(64 * GB), 512 * MB);
        assert_eq!(default_max_file_size(2 * GB), 512 * MB);
        assert_eq!(default_max_file_size(GB), 256 * MB);
        assert_eq!(default_max_file_size(512 * MB), 128 * MB);
        assert_eq!(default_max_file_size(1000 * MB + 123), 250 * MB);
        assert_eq!(default_max_file_size(64 * MB), 32 * MB);
        assert_eq!(default_max_file_size(0), 32 * MB);
    }

    #[test]
    fn test_check_memory_config_derives_mem_table_sizes() {
        let derive = |mem_table_max_size_mb: usize, file_size_mb: usize, bucket_num: usize| {
            let cfg = resolved(
                |cfg| {
                    cfg.memory.mem_table_max_size = mem_table_max_size_mb;
                    cfg.limit.max_file_size_in_memory = file_size_mb;
                    cfg.limit.max_file_size_on_disk = file_size_mb;
                    cfg.memory.mem_table_bucket_num = bucket_num;
                },
                16 * GB,
            );
            (
                cfg.memory.mem_table_bucket_num,
                cfg.limit.max_file_size_in_memory,
                cfg.limit.max_file_size_on_disk,
            )
        };
        // 8 GB local mode: 2 GB budget keeps 512 MB files in one bucket
        assert_eq!(derive(2 * 1024, 0, 0), (1, 512 * MB, 512 * MB));
        // 4 GB local mode: 1 GB budget shrinks the files so a bucket still holds four
        assert_eq!(derive(1024, 0, 0), (1, 256 * MB, 256 * MB));
        assert_eq!(derive(8 * 1024, 0, 0), (4, 512 * MB, 512 * MB));
        assert_eq!(derive(32 * 1024, 0, 0), (8, 512 * MB, 512 * MB));
        // explicit values are kept as is
        assert_eq!(derive(8 * 1024, 256, 3), (3, 256 * MB, 256 * MB));
        assert_eq!(derive(1024, 512, 0), (1, 512 * MB, 512 * MB));
    }
}

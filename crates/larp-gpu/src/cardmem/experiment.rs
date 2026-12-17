//! Process-local VRAM experiments. Never substitute the target for the DXGI budget.
use std::sync::LazyLock;

const MIB: u64 = 1 << 20;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Policy {
    target: Option<u64>,
    margin: Option<u64>,
    copy_percent: Option<u64>,
}

fn parse(value: &str, min: u64, max: u64) -> Option<u64> {
    value.trim().parse::<u64>().ok().filter(|n| (min..=max).contains(n))
}

fn setting(key: &str, min: u64, max: u64) -> Option<u64> {
    let value = std::env::var_os(key)?;
    let parsed = value.to_str().and_then(|s| parse(s, min, max));
    if parsed.is_none() {
        tracing::warn!(key, min, max, "VRAM experiment: ignoring invalid integer setting");
    }
    parsed
}

pub(super) static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    // Keep stock tests deterministic even when invoked in a tuned shell.
    if cfg!(test) {
        return Policy::default();
    }
    let policy = Policy {
        target: setting("LARP_VRAM_TARGET_MB", 1, u64::MAX / MIB).map(|n| n * MIB),
        margin: setting("LARP_VRAM_MARGIN_MB", 0, u64::MAX / MIB).map(|n| n * MIB),
        copy_percent: setting("LARP_VRAM_COPY_PERCENT", 1, 100),
    };
    if policy != Policy::default() {
        tracing::info!(
            target_mib = ?policy.target.map(|n| n / MIB),
            margin_mib = ?policy.margin.map(|n| n / MIB),
            copy_percent = ?policy.copy_percent,
            "VRAM experiment: target overrides margin, DXGI budget unchanged"
        );
        if policy.target.is_some() {
            tracing::warn!("Fixed VRAM target can exceed the current DXGI budget and cause paging or stutter");
        }
    }
    policy
});

impl Policy {
    pub(super) fn target(&self, budget: u64, stock_margin: u64) -> u64 {
        if budget == 0 {
            return 0;
        }
        self.target.unwrap_or_else(|| budget.saturating_sub(self.margin.unwrap_or(stock_margin)))
    }

    // A percentage replaces copy admission only. Leave compaction and pressure alone.
    pub(super) fn copy_cap(&self, budget: u64, stock: u64) -> u64 {
        self.copy_percent.map_or(stock, |pct| {
            ((u128::from(budget) * u128::from(pct)) / 100) as u64
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_override_preserves_stock_and_margin_tracks_budget() {
        let budget = 15232 * MIB;
        let stock = Policy::default();
        assert_eq!(stock.target(budget, budget / 32), 14756 * MIB);
        assert_eq!(stock.copy_cap(budget, 123), 123);
        let zero = Policy { margin: Some(0), ..Default::default() };
        assert_eq!(zero.target(budget, budget / 32), budget);
        let custom = Policy { margin: Some(256 * MIB), ..Default::default() };
        assert_eq!(custom.target(budget, 0), budget - 256 * MIB);
        assert_eq!(custom.target(128 * MIB, 0), 0);
    }

    #[test]
    fn fixed_target_wins_but_never_invents_a_budget() {
        let p = Policy { target: Some(15360 * MIB), margin: Some(0), copy_percent: Some(95) };
        assert_eq!(p.target(14000 * MIB, 0), 15360 * MIB);
        assert_eq!(p.target(0, 0), 0);
        assert_eq!(p.copy_cap(14000 * MIB, 0), 13300 * MIB);
        let full = Policy { copy_percent: Some(100), ..Default::default() };
        assert_eq!(full.copy_cap(u64::MAX, 0), u64::MAX);
    }

    #[test]
    fn invalid_values_fall_back_without_wrapping() {
        assert_eq!(parse(" 0 ", 0, 100), Some(0));
        for s in ["", "-1", "90.5", "101", "0", "auto"] {
            assert_eq!(parse(s, 1, 100), None);
        }
        assert_eq!(parse(&u64::MAX.to_string(), 0, u64::MAX / MIB), None);
    }
}

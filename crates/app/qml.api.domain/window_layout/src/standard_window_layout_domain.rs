use std::collections::BTreeSet;

use domain_columns_contracts::{ColumnSpec, ColumnsDomain};
use domain_window_layout_contracts::{LayoutView, WindowLayoutDomain};
use lune_core::{MAX_VOLUME_PERCENT, SortColumn, WindowState};

/// The narrowest a hideable column shrinks to before it drops out.
const MIN_SHRUNK_WIDTH: f64 = 40.0;

/// The window layout Lune ships with.
pub struct StandardWindowLayoutDomain {
    /// The main pane's columns, which the layout sizes.
    columns: Box<dyn ColumnsDomain>,
}

impl StandardWindowLayoutDomain {
    pub fn new(columns: Box<dyn ColumnsDomain>) -> Self {
        Self { columns }
    }
}

impl WindowLayoutDomain for StandardWindowLayoutDomain {
    fn view(&self, state: &WindowState) -> LayoutView {
        view(state)
    }

    fn fitted(
        &self,
        state: &WindowState,
        available_width: u32,
        available_height: u32,
        main_pane_width: u32,
    ) -> LayoutView {
        view(
            &state
                .clone()
                .fitted(available_width, available_height, main_pane_width),
        )
    }

    fn column_widths(&self, available: f64, hidden: &[String]) -> Vec<f64> {
        let hidden = self.columns.named(hidden);
        column_widths(&*self.columns, available, &hidden)
    }

    fn with_column_shown(
        &self,
        hidden: &BTreeSet<SortColumn>,
        column: &str,
        shown: bool,
    ) -> Option<BTreeSet<SortColumn>> {
        let column = SortColumn::from_name(column)?;
        let mut hidden = hidden.clone();
        let changed = if shown {
            hidden.remove(&column)
        } else {
            hidden.insert(column)
        };
        changed.then_some(hidden)
    }

    fn pixels(&self, value: f64) -> u32 {
        pixels(value)
    }

    fn percent(&self, volume: f64) -> u32 {
        percent(volume)
    }
}

/// The window layout as QML reads it.
fn view(state: &WindowState) -> LayoutView {
    LayoutView {
        width: state.width,
        height: state.height,
        maximized: state.maximized,
        filter_pane_width: state.filter_pane_width,
        queue_pane_width: state.queue_pane_width,
        queue_shown: state.queue_shown,
        hidden_columns: state.hidden_columns.iter().copied().collect(),
        album_grid: state.album_grid,
    }
}

/// When the row is too narrow, hideable columns shrink, then drop out from the
/// right; only then does the title, which takes what the others leave, shrink.
fn column_widths(
    columns: &dyn ColumnsDomain,
    available: f64,
    hidden: &BTreeSet<SortColumn>,
) -> Vec<f64> {
    let available = if available.is_finite() {
        available.max(0.0)
    } else {
        0.0
    };
    let shown: Vec<&'static ColumnSpec> = columns.shown(hidden);
    let spacing = columns.spacing();
    let natural = |size: &ColumnSpec| {
        size.max_share
            .map_or(size.width, |share| size.width.min(available * share))
    };
    let mut kept = vec![true; shown.len()];
    loop {
        let gaps = spacing * kept.iter().filter(|&&k| k).count().saturating_sub(1) as f64;
        let (mut fixed, mut flexible) = (0.0, 0.0);
        for (size, _) in shown.iter().zip(&kept).filter(|(_, k)| **k) {
            if size.hideable {
                flexible += natural(size);
            } else {
                fixed += natural(size);
            }
        }
        let scale = if flexible > 0.0 {
            ((available - fixed - gaps) / flexible).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let squeezed = shown
            .iter()
            .zip(&kept)
            .any(|(size, k)| *k && size.hideable && natural(size) * scale < MIN_SHRUNK_WIDTH);
        if squeezed
            && let Some(last) = shown
                .iter()
                .zip(&kept)
                .rposition(|(size, k)| *k && size.hideable)
        {
            kept[last] = false;
            continue;
        }
        let mut widths: Vec<f64> = shown
            .iter()
            .zip(&kept)
            .map(|(size, k)| match (k, size.hideable) {
                (false, _) => 0.0,
                (true, true) => (natural(size) * scale).floor(),
                (true, false) => natural(size),
            })
            .collect();
        if let Some(title) = shown
            .iter()
            .position(|size| size.column == SortColumn::Title)
        {
            let others: f64 = widths.iter().sum::<f64>() - widths[title];
            widths[title] = (available - gaps - others).max(0.0).floor();
        }
        return widths;
    }
}

/// QML sizes are reals. The cast saturates, and NaN becomes 0.
fn pixels(value: f64) -> u32 {
    value.round() as u32
}

/// A volume from 0.0 to 1.0 as a whole percentage; full for one that isn't
/// a number, as the player takes it.
fn percent(volume: f64) -> u32 {
    if volume.is_nan() {
        return MAX_VOLUME_PERCENT;
    }
    ((volume * 100.0).round() as u32).min(MAX_VOLUME_PERCENT)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use proptest::sample::select;

    use domain_columns::StandardColumnsDomain;

    use super::*;

    fn domain() -> StandardWindowLayoutDomain {
        StandardWindowLayoutDomain::new(Box::new(StandardColumnsDomain))
    }

    fn arb_hidden_columns() -> impl Strategy<Value = BTreeSet<SortColumn>> {
        prop::collection::btree_set(select(&SortColumn::ALL[..]), 0..=SortColumn::ALL.len())
    }

    fn widths(available: f64, hidden: &[SortColumn]) -> Vec<f64> {
        let hidden: Vec<String> = hidden
            .iter()
            .map(|column| column.name().to_owned())
            .collect();
        domain().column_widths(available, &hidden)
    }

    #[test]
    fn qml_sizes_round_to_whole_pixels() {
        assert_eq!(pixels(299.4), 299);
        assert_eq!(pixels(299.5), 300);
        assert_eq!(pixels(0.0), 0);
    }

    #[test]
    fn out_of_range_qml_sizes_saturate() {
        assert_eq!(pixels(-12.0), 0);
        assert_eq!(pixels(f64::NAN), 0);
        assert_eq!(pixels(f64::INFINITY), u32::MAX);
    }

    #[test]
    fn a_volume_saves_as_a_whole_percentage_in_range() {
        for (volume, saved) in [
            (0.0, 0),
            (0.304, 30),
            (0.305, 31),
            (1.0, 100),
            (-0.5, 0),
            (1.7, 100),
            (f64::INFINITY, 100),
            (f64::NAN, 100),
        ] {
            assert_eq!(percent(volume), saved, "{volume}");
        }
    }

    #[test]
    fn saved_hidden_columns_reach_qml_by_name() {
        let state = WindowState {
            hidden_columns: [SortColumn::Artist, SortColumn::BitRate].into(),
            ..WindowState::default()
        };
        assert_eq!(
            domain().view(&state).hidden_columns,
            [SortColumn::Artist, SortColumn::BitRate]
        );
    }

    #[test]
    fn the_saved_album_grid_reaches_qml() {
        let state = WindowState {
            album_grid: true,
            ..WindowState::default()
        };
        assert!(domain().view(&state).album_grid);
    }

    #[test]
    fn a_fitted_layout_is_the_fitted_state() {
        let state = WindowState::default();
        let fitted = domain().fitted(&state, 1920, 1080, 800);
        let expected = state.clone().fitted(1920, 1080, 800);
        assert_eq!(fitted.width, expected.width);
        assert_eq!(fitted.filter_pane_width, expected.filter_pane_width);
    }

    /// Display order: #, title, artist, file type, bit rate, time.
    #[test]
    fn a_wide_row_gives_the_title_what_the_others_leave() {
        assert_eq!(widths(1000.0, &[]), [32.0, 494.0, 220.0, 76.0, 72.0, 56.0]);
    }

    /// Row widths around where columns start to squeeze, and nonsense ones.
    fn arb_available() -> impl Strategy<Value = f64> {
        prop_oneof![
            4 => 0.0..1200.0,
            1 => Just(f64::NAN),
            1 => Just(f64::INFINITY),
            1 => Just(f64::NEG_INFINITY),
            1 => -100.0..0.0,
        ]
    }

    proptest! {
        #[test]
        fn showing_or_hiding_a_column_changes_only_that_column(
            hidden in arb_hidden_columns(),
            name in prop_oneof![select(&SortColumn::ALL[..]).prop_map(SortColumn::name), Just("nope"), Just("")],
            shown: bool,
        ) {
            let result = domain().with_column_shown(&hidden, name, shown);
            let Some(column) = SortColumn::from_name(name) else {
                prop_assert_eq!(result, None);
                return Ok(());
            };
            let mut expected = hidden.clone();
            if shown {
                expected.remove(&column);
            } else {
                expected.insert(column);
            }
            prop_assert_eq!(result, (expected != hidden).then_some(expected));
        }

        #[test]
        fn columns_squeeze_then_drop_from_the_right_before_the_title_shrinks(
            available in arb_available(),
            hidden in arb_hidden_columns(),
        ) {
            let names: Vec<String> =
                hidden.iter().map(|column| column.name().to_owned()).collect();
            let widths = domain().column_widths(available, &names);
            let row = if available.is_finite() { available.max(0.0) } else { 0.0 };
            let shown: Vec<&ColumnSpec> = domain_columns::StandardColumnsDomain.shown(&hidden);
            prop_assert_eq!(widths.len(), shown.len());
            let mut dropped = false;
            let mut title = None;
            for (size, &width) in shown.iter().zip(&widths) {
                prop_assert!(width >= 0.0 && width.fract() == 0.0, "{widths:?}");
                let natural = size.max_share.map_or(size.width, |share| size.width.min(row * share));
                if size.column == SortColumn::Title {
                    title = Some(width);
                } else if !size.hideable {
                    prop_assert_eq!(width, natural);
                } else if width == 0.0 {
                    dropped = true;
                } else {
                    prop_assert!(!dropped, "only the rightmost drop: {widths:?}");
                    prop_assert!((MIN_SHRUNK_WIDTH..=natural).contains(&width), "{widths:?}");
                }
            }
            let kept = widths.iter().filter(|&&w| w > 0.0).count() + usize::from(title == Some(0.0));
            let gaps = domain_columns::StandardColumnsDomain.spacing() * kept.saturating_sub(1) as f64;
            let used = widths.iter().sum::<f64>() + gaps;
            let hideable_shown = shown.iter().zip(&widths).any(|(s, &w)| s.hideable && w > 0.0);
            if hideable_shown {
                prop_assert!(used <= row, "the shown hideable columns fit: {widths:?}");
            }
            let title_width = domain_columns::StandardColumnsDomain
                .columns()
                .iter()
                .find(|s| s.column == SortColumn::Title)
                .unwrap()
                .width;
            match title {
                Some(title) if title > 0.0 => {
                    prop_assert!(row - 1.0 < used && used <= row, "the title fills the row: {widths:?}");
                    if hideable_shown {
                        prop_assert!(title >= title_width, "{widths:?}");
                    }
                }
                Some(_) => prop_assert!(!hideable_shown, "{widths:?}"),
                None => {}
            }
        }
    }
}

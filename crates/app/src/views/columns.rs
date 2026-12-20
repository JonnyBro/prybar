//! The look every table shares, and column widths saved in the UI state.

use std::sync::Arc;

use gpui_kit::component::table::{Column, DataTable, TableDelegate, TableEvent, TableState};
use gpui_kit::component::{ActiveTheme, Sizable, Size, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use jonny_rust_ui::table::{framed_table, table_frame};
use jonny_rust_ui::theme;

use crate::model::Model;
use crate::widgets::empty_state;

pub const ROW_HEIGHT: f32 = 34.;
/// For tables with pictures.
pub const PREVIEW_ROW_HEIGHT: f32 = 60.;
const PREVIEW_SIZE: f32 = 48.;
/// The picture and the cell's paddings.
pub const PREVIEW_WIDTH: f32 = PREVIEW_SIZE + 16.;

/// Widths from the last run, in column order. Empty until the user resizes.
#[derive(Debug, Clone, Default)]
pub struct SavedWidths(Vec<f32>);

impl SavedWidths {
	pub fn apply(&self, col_ix: usize, column: Column) -> Column {
		match self.0.get(col_ix) {
			Some(&width) if column.resizable && width.is_finite() && width >= 16. => {
				column.width(px(width))
			}
			_ => column,
		}
	}
}

pub trait Remembered: TableDelegate {
	const KEY: &'static str;
	fn widths_mut(&mut self) -> &mut SavedWidths;
}

/// Moving columns is off: cells are drawn by column index.
pub fn new_table<D: Remembered, V: 'static>(
	mut delegate: D,
	model: &Entity<Model>,
	window: &mut Window,
	cx: &mut Context<V>,
) -> (Entity<TableState<D>>, Subscription) {
	if let Some(saved) = model.read(cx).ui.columns.get(D::KEY) {
		*delegate.widths_mut() = SavedWidths(saved.clone());
	}
	let table = cx.new(|cx| TableState::new(delegate, window, cx).col_movable(false));
	let model = model.downgrade();
	let subscription = cx.subscribe(&table, move |_, _, event: &TableEvent, cx| {
		if let TableEvent::ColumnWidthsChanged(widths) = event {
			let widths: Vec<f32> = widths.iter().map(|w| w.as_f32()).collect();
			let _ = model.update(cx, |model, _| {
				model.ui.columns.insert(D::KEY.into(), widths);
				model.save_ui();
			});
		}
	});
	(table, subscription)
}

/// Fills the room it gets. `row_height` is for the 100% scale.
pub fn framed<D: TableDelegate>(
	table: &Entity<TableState<D>>,
	row_height: f32,
	cx: &App,
) -> AnyElement {
	let scale = theme::scale(cx);
	let table = DataTable::new(table)
		.bordered(false)
		.with_size(Size::Size(px(row_height * scale)))
		.header_row_height(px(ROW_HEIGHT * scale));
	// Only the frame: the header and the rows are the table's own.
	let frame = framed_table(Empty, table, 0, px(0.), cx).h_full();
	v_flex()
		.flex_1()
		.min_w_0()
		.min_h_0()
		.text_sm()
		.child(frame)
		.into_any_element()
}

/// The same frame with a text, for a table without rows.
pub fn framed_text(text: impl Into<SharedString>, cx: &App) -> AnyElement {
	table_frame(cx)
		.flex_1()
		.min_w_0()
		.child(empty_state(text, cx))
		.into_any_element()
}

/// `DataTable` puts cells at the top of the row.
pub fn centered(cell: AnyElement) -> Div {
	h_flex()
		.size_full()
		.child(div().flex_1().min_w_0().child(cell))
}

pub fn preview(image: Option<&Arc<Image>>, cx: &App) -> AnyElement {
	// The column has a fixed width, so a picture only shrinks with its row.
	let side = px(PREVIEW_SIZE * theme::scale(cx).min(1.));
	let theme = cx.theme();
	match image {
		Some(image) => img(image.clone())
			.size(side)
			.object_fit(ObjectFit::Cover)
			.rounded(theme.radius)
			.into_any_element(),
		None => div()
			.size(side)
			.rounded(theme.radius)
			.bg(theme.muted)
			.into_any_element(),
	}
}

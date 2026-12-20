use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Icon, Selectable, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::*;
use jonny_rust_ui::badge::{Badge, Tone};
use jonny_rust_ui::shell::status_bar;
use prybar_core::engine::TaskState;
use rust_i18n::t;

use super::Shell;
use crate::icons::AppIcon;

impl Shell {
	pub(super) fn status_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
		let model = self.model.read(cx);
		let running = model.running();
		let failed = model
			.tasks
			.iter()
			.filter(|t| t.snapshot.state == TaskState::Failed)
			.count();
		let status = if running > 0 {
			t!("tasks.running", n = running)
		} else if model.tasks.is_empty() {
			t!("tasks.none")
		} else {
			t!("tasks.count", n = model.tasks.len())
		};
		let toggle = Button::new("toggle-tasks")
			.icon(Icon::from(AppIcon::Tasks))
			.label(status.into_owned())
			.ghost()
			.xsmall()
			.tooltip(t!("tasks.toggle").into_owned())
			.selected(model.ui.tasks_open)
			.on_click(cx.listener(|this, _, _, cx| {
				this.model.update(cx, |model, cx| {
					model.ui.tasks_open = !model.ui.tasks_open;
					model.save_ui();
					cx.notify();
				});
			}));
		status_bar(cx)
			.px_2()
			.gap_2()
			.child(toggle)
			.when(failed > 0, |bar| {
				let text = t!("tasks.failed", n = failed).into_owned();
				bar.child(Badge::new(Tone::Danger, text))
			})
			.child(div().flex_1())
			.child(
				div()
					.pr_2()
					.text_color(cx.theme().muted_foreground)
					.child(format!("v{}", prybar_core::VERSION)),
			)
	}
}

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme, Sizable, WindowExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use jonny_rust_ui::appearance::AppearanceSettings;
use jonny_rust_ui::settings::{Section, Setting, SettingsPage, setting_group};
use jonny_rust_ui::theme::{Appearance, Mode};
use prybar_core::launcher;
use prybar_core::settings::{Language, Theme};
use rust_i18n::t;

use crate::icons::AppIcon;
use crate::model::Model;
use crate::widgets;

/// Language names stay in their own language.
const LANGUAGES: &[(&str, &str)] = &[("en", "English"), ("ru", "Русский")];

/// Editor commands offered as presets; %f is the file, %l the line.
const EDITORS: [&str; 6] = [
	"code -g %f:%l",
	"codium -g %f:%l",
	"kate --line %l %f",
	"zed %f:%l",
	"subl %f:%l",
	"gedit +%l %f",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
	Look,
	Tools,
	App,
}

impl Category {
	const ALL: [Self; 3] = [Self::Look, Self::Tools, Self::App];

	fn section(self) -> Section {
		match self {
			Self::Look => Section::look(),
			Self::Tools => Section::new(AppIcon::Tools, t!("set.tools").into_owned()),
			Self::App => Section::app(),
		}
	}
}

pub struct SettingsView {
	category: Category,
	model: Entity<Model>,
	environment: Entity<TextareaState>,
	editor: Entity<InputState>,
	_subscriptions: Vec<Subscription>,
}

impl SettingsView {
	pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
		let settings = model.read(cx).settings.clone();
		let environment = cx.new(|cx| {
			TextareaState::new(window, cx)
				.auto_grow(3, 10)
				.placeholder("MANGOHUD=0\n-DXVK_HUD")
				.default_value(settings.tool_environment.clone())
		});
		let editor = widgets::new_input(
			&settings.editor,
			t!("set.editor_placeholder").into_owned(),
			window,
			cx,
		);
		let subscriptions = vec![
			cx.observe(&model, |_, _, cx| cx.notify()),
			cx.subscribe(&environment, |this, input, event: &InputEvent, cx| {
				if matches!(event, InputEvent::Blur) {
					let text = input.read(cx).value().to_string();
					this.model.update(cx, |m, cx| {
						if m.settings.tool_environment != text {
							m.update_settings(|s| s.tool_environment = text, cx);
						}
					});
				}
			}),
			cx.subscribe(&editor, |this, input, event: &InputEvent, cx| {
				if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
					let text = input.read(cx).value().trim().to_owned();
					this.model.update(cx, |m, cx| {
						if m.settings.editor != text {
							m.update_settings(|s| s.editor = text, cx);
						}
					});
				}
			}),
		];
		Self {
			category: Category::Look,
			model,
			environment,
			editor,
			_subscriptions: subscriptions,
		}
	}

	fn set_language(
		&mut self,
		code: Option<&'static str>,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		let language = match code {
			Some("en") => Language::English,
			Some("ru") => Language::Russian,
			_ => Language::System,
		};
		rust_i18n::set_locale(language.locale());
		self.model
			.update(cx, |m, cx| m.update_settings(|s| s.language = language, cx));
		window.refresh();
	}

	fn set_appearance(&mut self, next: &Appearance, cx: &mut Context<Self>) {
		self.model.update(cx, |m, cx| {
			m.update_settings(
				|s| {
					s.theme = match next.mode {
						Mode::System => Theme::System,
						Mode::Dark => Theme::Dark,
						Mode::Light => Theme::Light,
					};
					s.dark_scheme.clone_from(&next.dark_scheme);
					s.light_scheme.clone_from(&next.light_scheme);
				},
				cx,
			);
		});
	}

	fn look(&self, cx: &mut Context<Self>) -> AppearanceSettings {
		let settings = &self.model.read(cx).settings;
		let language = match settings.language {
			Language::System => None,
			Language::English => Some("en"),
			Language::Russian => Some("ru"),
		};
		let view = cx.entity().downgrade();
		let for_language = view.clone();
		AppearanceSettings::new(crate::appearance(settings), move |next, _, cx| {
			let _ = view.update(cx, |this, cx| this.set_appearance(next, cx));
		})
		.languages(language, LANGUAGES, move |code, window, cx| {
			let _ = for_language.update(cx, |this, cx| this.set_language(code, window, cx));
		})
	}

	fn tools(&self, cx: &mut Context<Self>) -> Div {
		let use_game_tools = self.model.read(cx).settings.use_game_tools;
		let invalid = launcher::apply_environment_lines(
			&mut Default::default(),
			&self.environment.read(cx).value(),
		);
		let environment =
			v_flex()
				.gap_1p5()
				.child(Textarea::new(&self.environment))
				.when(!invalid.is_empty(), |this| {
					this.child(div().text_sm().text_color(cx.theme().warning).child(
						t!("set.environment_invalid", lines = invalid.join(", ")).into_owned(),
					))
				});
		let packers = Checkbox::new("use-game-tools")
			.label(t!("set.use_game_tools").into_owned())
			.checked(use_game_tools)
			.on_click(cx.listener(|this, checked: &bool, _, cx| {
				let checked = *checked;
				this.model.update(cx, |m, cx| {
					m.update_settings(|s| s.use_game_tools = checked, cx)
				});
			}));
		let editor = h_flex()
			.gap_2()
			.child(div().flex_1().child(Input::new(&self.editor).small()))
			.child(self.editor_presets());
		setting_group(
			None,
			[
				Setting::new(t!("set.proton"), h_flex().child(self.proton_button(cx)))
					.hint(t!("set.proton_hint"))
					.into_any_element(),
				Setting::new(t!("set.environment"), environment)
					.hint(t!("set.environment_hint"))
					.into_any_element(),
				Setting::new(t!("set.packers"), packers)
					.hint(t!("set.use_game_tools_hint"))
					.into_any_element(),
				Setting::new(t!("set.editor"), editor)
					.hint(t!("set.editor_hint"))
					.into_any_element(),
			],
		)
	}

	fn app(&self, cx: &mut Context<Self>) -> Div {
		let updates = Checkbox::new("check-updates")
			.label(t!("set.check_updates").into_owned())
			.checked(!self.model.read(cx).settings.skip_update_check)
			.on_click(cx.listener(|this, checked: &bool, _, cx| {
				let skip = !*checked;
				this.model.update(cx, |m, cx| {
					m.update_settings(|s| s.skip_update_check = skip, cx)
				});
			}));
		setting_group(
			None,
			[
				Setting::new(t!("set.updates"), updates).into_any_element(),
				Setting::new(t!("set.desktop"), self.desktop_buttons(cx))
					.hint(t!("set.desktop_hint"))
					.into_any_element(),
			],
		)
	}

	fn desktop_buttons(&self, cx: &mut Context<Self>) -> AnyElement {
		if !crate::desktop::AVAILABLE {
			return div()
				.text_sm()
				.text_color(cx.theme().muted_foreground)
				.child(t!("set.desktop_debug").into_owned())
				.into_any_element();
		}
		let installed = crate::desktop::is_installed();
		let run = |install: bool| {
			move |_: &mut Self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>| {
				let result = if install {
					crate::desktop::install()
				} else {
					crate::desktop::uninstall()
				};
				let note = match result {
					Ok(()) if install => {
						Notification::success(t!("set.desktop_added").into_owned())
					}
					Ok(()) => Notification::info(t!("set.desktop_removed").into_owned()),
					Err(e) => Notification::error(e),
				};
				window.push_notification(note, cx);
				cx.notify();
			}
		};
		h_flex()
			.gap_2()
			.child(
				Button::new("desktop-install")
					.small()
					.outline()
					.label(if installed {
						t!("set.desktop_update")
					} else {
						t!("set.desktop_add")
					})
					.on_click(cx.listener(run(true))),
			)
			.when(installed, |this| {
				this.child(
					Button::new("desktop-remove")
						.small()
						.ghost()
						.label(t!("set.desktop_remove"))
						.on_click(cx.listener(run(false))),
				)
			})
			.into_any_element()
	}

	fn proton_button(&self, cx: &mut Context<Self>) -> AnyElement {
		let model = self.model.read(cx);
		let own = t!("set.proton_own").into_owned();
		let mut tools: Vec<(String, String)> = Vec::new();
		for tool in &model.games.compat_tools {
			if !tools.iter().any(|(name, _)| *name == tool.name) {
				tools.push((tool.name.clone(), tool.display_name.clone()));
			}
		}
		let current = model.settings.proton.clone();
		let label = match &current {
			None => own.clone(),
			Some(name) => tools.iter().find(|(n, _)| n == name).map_or_else(
				|| t!("set.proton_missing", name = name).into_owned(),
				|(_, d)| d.clone(),
			),
		};
		let model = self.model.downgrade();
		Button::new("proton")
			.label(label)
			.small()
			.outline()
			.dropdown_caret(true)
			.dropdown_menu(move |menu, _, _| {
				let reset = model.clone();
				let mut menu = menu.item(
					PopupMenuItem::new(own.clone())
						.checked(current.is_none())
						.on_click(move |_, _, cx| {
							let _ = reset.update(cx, |m, cx| {
								m.update_game_settings(|s| s.proton = None, cx)
							});
						}),
				);
				for (name, display) in &tools {
					let model = model.clone();
					let chosen = name.clone();
					menu = menu.item(
						PopupMenuItem::new(display.clone())
							.checked(current.as_deref() == Some(name))
							.on_click(move |_, _, cx| {
								let chosen = chosen.clone();
								let _ = model.update(cx, |m, cx| {
									m.update_game_settings(|s| s.proton = Some(chosen), cx);
								});
							}),
					);
				}
				menu
			})
			.into_any_element()
	}

	fn editor_presets(&self) -> AnyElement {
		let editor = self.editor.clone();
		Button::new("editor-presets")
			.label(t!("set.editor_presets"))
			.small()
			.outline()
			.dropdown_caret(true)
			.dropdown_menu(move |mut menu, _, _| {
				let presets =
					std::iter::once((t!("set.editor_default").into_owned(), String::new()))
						.chain(EDITORS.iter().map(|e| ((*e).to_owned(), (*e).to_owned())));
				for (label, command) in presets {
					let editor = editor.clone();
					menu = menu.item(PopupMenuItem::new(label).on_click(move |_, window, cx| {
						widgets::set_text(&editor, command.clone(), window, cx);
						let editor = editor.clone();
						// Applied right away, without waiting for the field to lose focus.
						window.defer(cx, move |window, cx| {
							editor.update(cx, |state, cx| state.focus(window, cx));
						});
					}));
				}
				menu
			})
			.into_any_element()
	}
}

impl Render for SettingsView {
	fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let content = match self.category {
			Category::Look => self.look(cx).into_any_element(),
			Category::Tools => self.tools(cx).into_any_element(),
			Category::App => self.app(cx).into_any_element(),
		};
		let active = Category::ALL
			.iter()
			.position(|c| *c == self.category)
			.unwrap_or(0);
		let view = cx.entity().downgrade();
		SettingsPage::new(
			Category::ALL.map(Category::section),
			active,
			content,
			move |ix, _, cx| {
				let _ = view.update(cx, |this, cx| {
					this.category = Category::ALL[ix];
					cx.notify();
				});
			},
		)
	}
}

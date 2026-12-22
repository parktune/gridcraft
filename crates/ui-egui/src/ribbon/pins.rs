//! Menu commands pinned to the title bar: right-click a ribbon menu item to pin it beside Undo and
//! Redo, right-click it again (or its button) to unpin it, and drag the buttons to reorder them.
//! Buttons that would reach the workbook title are listed in the More commands menu instead.

use super::controls::act;
use super::{Align2, Icon, Rect, Sense, SheetApp, Stroke, Tokens, Ui, icons, json, menu_items, pos2, theme, vec2};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

/// Width of a title-bar button.
const BUTTON_W: f32 = 26.0;

/// A menu item pinned to the title bar.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    /// The menu item's English text, the key its translation is looked up with.
    pub label: String,
    /// The command it runs, or `dialog:` and the dialog it opens.
    pub command: String,
    #[serde(default)]
    pub params: Json,
}

impl Pin {
    fn runs(&self, command: &str, params: &Json) -> bool {
        self.command == command && self.params == *params
    }

    /// The button's name. Items such as Fill's "Down" only make sense with their menu's name.
    fn name(&self, app: &SheetApp) -> String {
        let lang = app.ui.language;
        let label = match self.command.as_str() {
            "dialog:protectSheet" if app.active_sheet_protected() => "Unprotect Sheet…",
            "dialog:protectSheet" => "Protect Sheet…",
            _ => &self.label,
        };
        match menu_of(&self.command, &self.params) {
            Some(menu) => format!("{}: {}", lang.tr(menu), lang.tr(label)),
            None => lang.tr(label).to_string(),
        }
    }
}

/// The open Pin / Unpin menu.
pub struct PinMenu {
    pin: Pin,
    at: egui::Pos2,
    viewport: egui::ViewportId,
    opened: u64,
}

/// Reads saved pins, dropping any that can't be read rather than failing the other preferences.
pub(crate) fn lenient<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Pin>, D::Error> {
    let saved = Json::deserialize(d)?;
    Ok(saved.as_array().into_iter().flatten().filter_map(|pin| Pin::deserialize(pin).ok()).collect())
}

/// The menu whose name an item needs beside its own.
fn menu_of(command: &str, params: &Json) -> Option<&'static str> {
    Some(match command {
        "edit.fillDown" | "edit.fillRight" | "edit.fillUp" | "edit.fillLeft" | "dialog:series" => "Fill",
        "data.clearFilter" | "data.reapply" => "Filter",
        "edit.goToSpecial" => "Go To Special",
        "formulas.calculationOptions" => "Calculation Options",
        "home.orientation" => "Orientation",
        "home.borders" => "Borders",
        "home.conditionalFormat" => match params["rule"]["type"].as_str() {
            Some("dataBar") => "Data Bars",
            Some("colorScale") => "Color Scales",
            Some("iconSet") => "Icon Sets",
            _ => "Conditional Formatting",
        },
        "dialog:cfQuick" | "dialog:newFormattingRule" | "dialog:manageRules" => "Conditional Formatting",
        "insert.chart" => "Chart",
        "insert.shape" => "Shapes",
        "dialog:insertPicture" => "Pictures",
        "dialog:sparkline" => "Sparklines",
        "pageLayout.margins" => "Margins",
        "pageLayout.size" => "Paper Size",
        "pageLayout.theme" => "Themes",
        _ => return None,
    })
}

/// The icon for a pinned item, and whether it is the menu's icon, shared with other items and so
/// told apart by the initials of the item's name.
fn icon_of(command: &str, params: &Json) -> (Icon, bool) {
    match command {
        "home.autofitColumnWidth" => (Icon::AutofitColumn, false),
        "home.autofitRowHeight" => (Icon::AutofitRow, false),
        "home.insertRows" => (Icon::InsertRow, false),
        "home.insertColumns" => (Icon::InsertColumn, false),
        "home.deleteRows" => (Icon::DeleteRow, false),
        "home.deleteColumns" => (Icon::DeleteColumn, false),
        "edit.paste" => (Icon::Paste, false),
        "home.mergeCenter" => (Icon::Merge, false),
        "home.lockCell" => (Icon::Lock, false),
        "edit.fillDown" => (Icon::FillDown, false),
        "data.sortAscending" => (Icon::SortAsc, false),
        "data.sortDescending" => (Icon::SortDesc, false),
        "data.filter" => (Icon::Filter, false),
        "dialog:find" if params["replace"] != true => (Icon::Find, false),
        "view.freezePanes" => (Icon::Freeze, false),
        "formulas.calculateNow" => (Icon::Calc, false),
        "edit.pasteSpecial" | "dialog:pasteSpecial" | "dialog:fromClipboard" => (Icon::Paste, true),
        "home.underline" => (Icon::Underline, true),
        "home.orientation" => (Icon::Orientation, true),
        "home.borders" => (Icon::Borders, true),
        "home.mergeAcross" | "home.mergeCells" | "home.unmergeCells" => (Icon::Merge, true),
        "home.numberFormat" => (Icon::Currency, true),
        "home.insertSheet" | "dialog:insertCells" => (Icon::Insert, true),
        "home.deleteSheet" | "dialog:deleteCells" => (Icon::Delete, true),
        "home.conditionalFormat" | "home.clearRules" | "dialog:cfQuick" | "dialog:newFormattingRule" | "dialog:manageRules" => {
            (Icon::CondFormat, true)
        }
        "data.clearFilter" | "data.reapply" => (Icon::Filter, true),
        "dialog:sort" => (Icon::SortFilter, true),
        "dialog:find" | "dialog:goTo" | "dialog:goToSpecial" | "edit.goToSpecial" => (Icon::Find, true),
        "data.getData" => (Icon::Table, true),
        "dialog:dataValidation" | "data.circleInvalid" | "data.validation" | "dialog:errorChecking" => (Icon::Validation, true),
        "formulas.traceError" => (Icon::Trace, true),
        "formulas.calculationOptions" => (Icon::Calc, true),
        "insert.chart" => (
            match params["type"].as_str() {
                Some("column" | "bar") => Icon::ChartBar,
                Some("line" | "area") => Icon::ChartLine,
                Some("pie" | "doughnut") => Icon::ChartPie,
                Some("scatter" | "bubble") => Icon::ChartScatter,
                _ => Icon::Chart,
            },
            true,
        ),
        "insert.shape" => (Icon::Shapes, true),
        "dialog:insertPicture" => (Icon::Picture, true),
        "dialog:sparkline" => (Icon::Sparkline, true),
        "pageLayout.theme" => (Icon::Theme, true),
        "pageLayout.margins" | "dialog:pageSetup" => (Icon::Margins, true),
        "pageLayout.orientation" => (Icon::Orient, true),
        "pageLayout.size" => (Icon::Paper, true),
        "pageLayout.printArea" => (Icon::PrintArea, true),
        "pageLayout.breaks" => (Icon::PageBreak, true),
        "file.saveAs" => (Icon::Save, true),
        "file.new" | "file.open" => (Icon::Sheet, true),
        _ if command.starts_with("edit.fill") || matches!(command, "dialog:series" | "edit.flashFill") => (Icon::FillDown, true),
        _ if command.starts_with("edit.clear") => (Icon::Eraser, true),
        _ if command.starts_with("review.") || command == "dialog:comment" => (Icon::Note, true),
        _ if command.starts_with("view.") => (Icon::Freeze, true),
        _ => (Icon::Format, true),
    }
}

/// Runs a menu item: a command, or the dialog named after `dialog:`.
pub(super) fn run(app: &mut SheetApp, command: &str, params: Json) {
    match command {
        "edit.paste" => app.paste_from_clipboard(),
        "file.print" => app.print_now(params),
        // A cell without an error, or one its error starts in without references, has no arrows:
        // the ones shown stay.
        "formulas.traceError" => {
            if let Ok(r) = app.run(command, params)
                && r["arrows"].as_array().is_some_and(|a| !a.is_empty())
            {
                app.grid.trace = crate::grid::Trace::new(app, r);
            }
        }
        _ => match command.strip_prefix("dialog:") {
            Some(dialog) => app.open_dialog(dialog, params),
            None => act(app, command, params),
        },
    }
}

/// A menu item that runs `command` and can be pinned.
pub(super) fn item(app: &mut SheetApp, ui: &mut Ui, label: &str, command: &str, params: Json) {
    let response = ui.button(app.ui.language.tr(label));
    offer(app, &response, label, command, &params);
    if response.clicked() {
        run(app, command, params);
        ui.close();
    }
}

/// Opens the Pin / Unpin menu when `response`, a menu item, is right-clicked (or Shift+F10 is
/// pressed on it). Items for one particular chart are left out: that chart may be gone later.
pub(super) fn offer(app: &mut SheetApp, response: &egui::Response, label: &str, command: &str, params: &Json) {
    let key = response.has_focus() && response.ctx.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, egui::Key::F10));
    if !(key || response.secondary_clicked()) || params.get("chart").is_some() {
        return;
    }
    let at = response.interact_pointer_pos().filter(|_| !key).unwrap_or(response.rect.left_bottom());
    app.pin_menu = Some(PinMenu {
        pin: Pin { label: label.into(), command: command.into(), params: params.clone() },
        at,
        viewport: response.ctx.viewport_id(),
        opened: response.ctx.cumulative_frame_nr(),
    });
}

/// The Pin / Unpin menu. It is a window of its own because the menu it was opened from closes on
/// the same click.
pub(super) fn pin_menu(app: &mut SheetApp, ctx: &egui::Context) {
    let Some(menu) = app.pin_menu.take_if(|m| m.viewport == ctx.viewport_id()) else { return };
    let pinned = app.ui.pinned.iter().position(|p| p.runs(&menu.pin.command, &menu.pin.params));
    let text = app.ui.language.tr(if pinned.is_some() { "Unpin from Title Bar" } else { "Pin to Title Bar" });
    let shown = egui::Area::new(egui::Id::unique("pin_menu")).fixed_pos(menu.at).order(egui::Order::Foreground).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            let button = ui.add(egui::Button::new(text).frame_when_inactive(false).min_size(vec2(170.0, 22.0)));
            if ctx.cumulative_frame_nr() <= menu.opened + 1 {
                button.request_focus();
            }
            button.clicked()
        })
    });
    if shown.inner.inner {
        ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter);
            i.consume_key(egui::Modifiers::NONE, egui::Key::Space);
        });
        match pinned {
            Some(at) => act(app, "app.titleBar.unpin", json!({"index": at})),
            None => app.ui.pinned.push(menu.pin),
        }
        return;
    }
    // The click that opened the menu is not one outside it.
    let outside = ctx.cumulative_frame_nr() > menu.opened + 1
        && ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !shown.response.rect.contains(p)));
    if !outside && !crate::framework::consume_escape(ctx) {
        app.pin_menu = Some(menu);
    }
}

/// Draws the pinned buttons that end before `limit`, and returns how many that is. Room is kept for
/// the More commands button that follows them.
pub(super) fn buttons(app: &mut SheetApp, ui: &mut Ui, height: f32, limit: f32) -> usize {
    let step = BUTTON_W + ui.spacing().item_spacing.x;
    let room = ((limit - ui.cursor().left() - BUTTON_W) / step).floor().max(0.0) as usize;
    let pins: Vec<Pin> = app.ui.pinned.iter().take(room).cloned().collect();
    let t = Tokens::get(ui.ctx());
    let mut drawn = Vec::with_capacity(pins.len());
    for (i, pin) in pins.iter().enumerate() {
        let name = pin.name(app);
        let (rect, response) = ui.push_id(("pinned", i), |ui| ui.allocate_exact_size(vec2(BUTTON_W, height), Sense::click_and_drag())).inner;
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        if response.is_pointer_button_down_on() {
            ui.painter().rect_filled(rect, 4.0, t.pressed);
        } else if response.hovered() || response.has_focus() {
            ui.painter().rect_filled(rect, 4.0, t.hover);
        }
        let (icon, lettered) = icon_of(&pin.command, &pin.params);
        let shift = if lettered { vec2(-3.0, -2.0) } else { vec2(0.0, 0.0) };
        icons::paint(ui.painter(), Rect::from_center_size(rect.center() + shift, vec2(16.0, 16.0)), icon, t.text_dim);
        if lettered {
            let words = app.ui.language.tr(&pin.label).split_whitespace();
            let initials: String = words.filter_map(|w| w.chars().find(|c| c.is_alphanumeric())).take(2).flat_map(char::to_uppercase).collect();
            let initials = ui.painter().layout_no_wrap(initials, theme::ui_bold(9.0), t.text);
            let badge = Align2::RIGHT_BOTTOM.anchor_size(rect.center() + vec2(13.0, 12.0), initials.size());
            ui.painter().rect_filled(badge.expand2(vec2(1.5, -1.0)), 2.0, t.window);
            ui.painter().galley(badge.min, initials, t.text);
        }
        let response = response.on_hover_text(&name);
        offer(app, &response, &pin.label, &pin.command, &pin.params);
        if response.clicked() {
            run(app, &pin.command, pin.params.clone());
        }
        drawn.push(response);
    }
    drag(app, ui, &drawn);
    drawn.len()
}

/// Reorders the pinned buttons: a line shows where the dragged one lands when it is let go.
fn drag(app: &mut SheetApp, ui: &Ui, drawn: &[egui::Response]) {
    let Some(from) = drawn.iter().position(|r| r.dragged() || r.drag_stopped()) else { return };
    let Some(pointer) = ui.ctx().pointer_interact_pos() else { return };
    let before = drawn.iter().filter(|r| r.rect.center().x < pointer.x).count();
    if drawn[from].drag_stopped() {
        let to = if before > from { before - 1 } else { before };
        if to != from {
            act(app, "app.titleBar.move", json!({"from": from, "to": to}));
        }
        return;
    }
    let gap = ui.spacing().item_spacing.x / 2.0;
    let x = drawn.get(before).map_or_else(|| drawn[drawn.len() - 1].rect.right() + gap, |r| r.rect.left() - gap);
    let rect = drawn[from].rect;
    ui.painter().line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], Stroke::new(2.0, Tokens::get(ui.ctx()).accent));
}

/// The pinned items past the first `shown`, at the top of the More commands menu.
pub(super) fn overflow(app: &mut SheetApp, ui: &mut Ui, shown: usize) {
    let rest: Vec<Pin> = app.ui.pinned.iter().skip(shown).cloned().collect();
    if rest.is_empty() {
        return;
    }
    let items: Vec<(&str, &str, Json)> = rest.iter().map(|p| (p.label.as_str(), p.command.as_str(), p.params.clone())).collect();
    menu_items(app, ui, &items);
    ui.separator();
}

/// The commands behind the title bar's pinned buttons; `None` when `id` is not one of them.
pub(crate) fn command(app: &mut SheetApp, id: &str, p: &Json) -> Option<Result<Json, String>> {
    let count = app.ui.pinned.len();
    let index = |key: &str| {
        p.get(key)
            .and_then(Json::as_u64)
            .and_then(|i| usize::try_from(i).ok())
            .filter(|i| *i < count)
            .ok_or_else(|| format!("`{key}` must be the position of one of the {count} pinned commands, counted from 0"))
    };
    let done = match id {
        "app.titleBar.pin" => {
            // Only the command itself: a button that runs with chosen parameters is pinned from
            // its menu, where the user sees what it does.
            let wanted = p.get("command").and_then(Json::as_str).unwrap_or("");
            match gridcraft_engine::cmd::find_command(wanted) {
                Some(spec) => {
                    if !app.ui.pinned.iter().any(|pin| pin.runs(spec.id, &json!({}))) {
                        app.ui.pinned.push(Pin { label: spec.label.into(), command: spec.id.into(), params: json!({}) });
                    }
                    Ok(())
                }
                None => Err(format!("unknown command {wanted:?}")),
            }
        }
        "app.titleBar.unpin" => index("index").map(|at| {
            app.ui.pinned.remove(at);
        }),
        "app.titleBar.move" => index("from").and_then(|from| Ok((from, index("to")?))).map(|(from, to)| {
            let pin = app.ui.pinned.remove(from);
            app.ui.pinned.insert(to, pin);
        }),
        _ => return None,
    };
    Some(done.map(|()| json!({"pinned": app.ui.pinned})))
}

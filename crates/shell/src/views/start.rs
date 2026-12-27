//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const COLS: usize = 6;
const TILE: f32 = 92.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;

/// Folders shown in Start: user's saved folders, or auto-grouped on first use.
pub fn folders(st: &State) -> Vec<smooth_core::config::StartFolder> {
    if let Some(f) = &st.cfg.bar.start_folders {
        return f.clone();
    }
    let apps: Vec<(String, String)> = st.apps.iter().map(|a| (a.id.clone(), st.app_name(&a.id))).collect();
    smooth_core::tasks::auto_folders(&apps)
}
/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
/// The apps listed below the pins.
fn listed(st: &State) -> &[smooth_platform::apps::App] {
    if st.cfg.search.all_apps {
        &st.apps
    } else {
        &[]
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    if let Some(fid) = &st.start_folder {
        let count = folders(st).into_iter().find(|f| &f.id == fid).map_or(0, |f| f.apps.len());
        let rows = count.div_ceil(COLS).clamp(1, 3) as f32;
        return (640.0, (PAD + 48.0 + 12.0 + 82.0 + rows * TILE + 10.0 + 40.0 + PAD).min(ctx.h - 24.0));
    }
    let fold_rows = folders(st).len().div_ceil(COLS).min(2) as f32;
    let color_bar = if st.start_color_bar { 32.0 } else { 0.0 };
    let fold_h = if fold_rows > 0.0 { 32.0 + color_bar + fold_rows * TILE } else { 32.0 + color_bar };
    let pins = pinned(st).len().div_ceil(COLS).clamp(1, 3) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if listed(st).is_empty() { 0.0 } else { 34.0 + 2.4 * TILE };
    let list = fold_h + 30.0 + pins * TILE + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    (640.0, (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c, rtl) = (ui.st, ui.c, ui.rtl());
    let mut a = ui.p.area().inset(PAD, PAD);
    let top = a.cut_top(48.0);
    ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
    a.cut_top(12.0);
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    if let Some(fid) = st.start_folder.clone() {
        let f = folders(st).into_iter().find(|f| f.id == fid);
        let cur_color = f.as_ref().map(|x| x.color.as_str()).unwrap_or("");
        let mut head = a.cut_top(38.0);
        ui.icon_button(head.cut_start(36.0, rtl).center(32.0, 32.0), ui.dir_icon(g::BACK, g::RIGHT), tr("Back"), Act::FolderOpen(None));
        head.cut_start(8.0, rtl);
        ui.icon_button(head.cut_end(36.0, rtl).center(32.0, 32.0), g::DELETE, tr("Delete"), Act::FolderDelete(fid.clone()));
        head.cut_end(8.0, rtl);
        ui.field(head, Field::FolderName, tr("Folder"), None, 14.0);
        a.cut_top(8.0);
        let mut strip = a.cut_top(28.0);
        a.cut_top(8.0);
        let palette = ["", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#4ade80", "#2dd4bf"];
        for hex in palette {
            let dot = strip.cut_start(28.0, rtl).center(22.0, 22.0);
            let col = smooth_core::color::Color::parse(hex).unwrap_or(c.accent);
            ui.p.circle(dot.cx(), dot.cy(), 8.5, col);
            if hex.is_empty() {
                ui.center("A", dot, 10.0, 600, smooth_core::color::rgb(0x101014));
            }
            if cur_color == hex {
                ui.p.ring(dot.cx(), dot.cy(), 11.0, 1.8, 1.0, c.text, c.text);
            }
            ui.spot(dot, if hex.is_empty() { tr("Automatic") } else { hex }, 11.0, Act::FolderColor(fid.clone(), hex.into())).role = Role::Radio(cur_color == hex);
        }
        let rows = f.map_or(0, |x| x.apps.len()).div_ceil(COLS).max(1) as f32;
        ui.out.body = Some((a, rows * TILE));
    } else {
        let fold_rows = folders(st).len().div_ceil(COLS) as f32;
        let color_bar = if st.start_color_bar { 32.0 } else { 0.0 };
        let fold_h = 32.0 + color_bar + fold_rows * TILE;
        let list = fold_h
            + 30.0
            + pinned(st).len().div_ceil(COLS).max(1) as f32 * TILE
            + if recent(st) > 0 { 34.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
            + if listed(st).is_empty() { 0.0 } else { 34.0 + listed(st).len().div_ceil(COLS) as f32 * TILE };
        ui.out.body = Some((a, list));
    }

    let me = foot.cut_start(260.0, rtl);
    let pic = rect(if rtl { me.right() - 30.0 } else { me.x }, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(if rtl { me.x } else { pic.right() + 10.0 }, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_end(40.0, rtl);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, id: &str) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    let dragging = ui.st.start_drag.as_ref().is_some_and(|d| matches!(&d.kind, DragItem::App(a) if a == id));
    let hovering = ui.st.start_drag.as_ref().is_some_and(|d| matches!(&d.hovered, Some(DragItem::App(a)) if a == id));
    if dragging {
        ui.p.fill(q, 16.0, ui.c.accent.alpha(0.16));
        ui.p.stroke(q, 16.0, 1.5, ui.c.accent.alpha(0.75));
    } else if hovering {
        ui.p.fill(q, 16.0, ui.c.accent.alpha(0.18));
        ui.p.stroke(q.inset(-1.0, -1.0), 17.0, 3.0, ui.c.accent.alpha(0.45));
        ui.p.stroke(q, 16.0, 2.0, ui.c.accent.alpha(0.95));
    }
    let s = ui.spot(q, &name, 16.0, Act::Launch(id.into()));
    s.alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    s.drag = Some(format!("app:{id}"));
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

fn folder_tile(ui: &mut Ui, r: Rect, idx: usize, f: &smooth_core::config::StartFolder) {
    let (st, c) = (ui.st, ui.c);
    let mut q = r.inset(4.0, 3.0);
    if let Some(drag) = &st.start_drag {
        if st.look.animations {
            let t = drag.started.elapsed().as_secs_f32();
            let dx = (t * 14.0 + idx as f32 * 1.3).sin() * 1.4;
            let dy = (t * 11.0 + idx as f32 * 1.7).cos() * 0.9;
            q = q.offset(dx, dy);
        }
    }
    let col = smooth_core::color::Color::parse(&f.color).unwrap_or(c.accent);
    let hovering = st.start_drag.as_ref().is_some_and(|d| {
        let same = matches!(&d.kind, DragItem::Folder(id) if id == &f.id);
        !same && matches!(&d.hovered, Some(DragItem::Folder(hid)) if hid == &f.id)
    });
    ui.p.fill(q, 16.0, col.alpha(if hovering { 0.18 } else { 0.08 }));
    ui.p.stroke(q.inset(-1.0, -1.0), 17.0, if hovering { 3.5 } else { 2.8 }, col.alpha(if hovering { 0.45 } else { 0.25 }));
    ui.p.stroke(q, 16.0, if hovering { 2.2 } else { 1.4 }, col.alpha(if hovering { 1.0 } else { 0.85 }));
    let mini = rect(q.cx() - 21.0, q.y + 10.0, 42.0, 42.0);
    let cells = mini.columns(2, 2.0);
    for (k, app_id) in f.apps.iter().take(4).enumerate() {
        let cbox = rect(cells[k % 2].x, mini.y + (k / 2) as f32 * 22.0, 20.0, 20.0);
        let key = st.cfg.bar.icons.get(app_id).map_or(app_id.as_str(), |s| s.as_str());
        ui.picture(&IconRef::App(key.into()), cbox);
    }
    ui.center(&f.name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 600, c.text);
    let s = ui.spot(q, &f.name, 16.0, Act::FolderOpen(Some(f.id.clone())));
    s.alt = Act::Open(What::Menu(Menu::Folder(f.id.clone())));
    s.drag = Some(format!("folder:{}", f.id));
}

pub fn body(ui: &mut Ui) {
    let (st, c, rtl) = (ui.st, ui.c, ui.rtl());
    let mut a = ui.p.area();
    if let Some(fid) = &st.start_folder {
        let Some(f) = folders(st).into_iter().find(|f| &f.id == fid) else { return };
        if f.apps.is_empty() {
            ui.empty(a, g::FOLDER, tr("Nothing here yet"), tr("Drag apps into a folder or right-click to add"));
            return;
        }
        for row in f.apps.chunks(COLS) {
            for (id, r) in row.iter().zip(a.cut_top(TILE).columns_dir(COLS, 0.0, rtl)) {
                tile(ui, r, id);
            }
        }
        return;
    }
    let f_list = folders(st);
    let mut fhead = a.cut_top(32.0);
    ui.icon_button(fhead.cut_end(28.0, rtl).center(26.0, 26.0), g::ADD, tr("New folder"), Act::FolderCreate).tip = Some(tr("New folder").into());
    let brush = fhead.cut_end(28.0, rtl).center(26.0, 26.0);
    if st.start_color_bar {
        ui.p.fill(brush, 13.0, c.accent.alpha(0.18));
        ui.p.icon(g::BRUSH, brush, 14.0, c.accent);
        ui.spot(brush, tr("Sort by colour"), 13.0, Act::FolderColorBar).tip = Some(tr("Sort by colour").into());
    } else {
        ui.icon_button(brush, g::BRUSH, tr("Sort by colour"), Act::FolderColorBar).tip = Some(tr("Sort by colour").into());
    }
    ui.icon_button(fhead.cut_end(28.0, rtl).center(26.0, 26.0), g::TEXT, tr("Sort by name"), Act::FolderSort(FolderSort::Name)).tip = Some(tr("Sort by name").into());
    ui.text(tr("Folders"), fhead.inset(6.0, 0.0), 13.0, 600, c.dim);
    if st.start_color_bar {
        let bar = a.cut_top(26.0).inset(4.0, 0.0);
        a.cut_top(6.0);
        ui.p.fill(bar, 13.0, c.well);
        let mut row = bar.inset(8.0, 0.0);
        let all_on = st.start_color_filter.is_none();
        let all_r = row.cut_start(44.0, rtl).center(40.0, 20.0);
        if all_on {
            ui.p.fill(all_r, 10.0, c.raised);
        }
        ui.center(tr("All"), all_r, 11.5, if all_on { 600 } else { 400 }, if all_on { c.text } else { c.dim });
        ui.spot(all_r, tr("All"), 10.0, Act::FolderSortColor(None)).role = Role::Radio(all_on);
        row.cut_start(6.0, rtl);
        for hex in ["", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#4ade80", "#2dd4bf"] {
            let dot = row.cut_start(24.0, rtl).center(20.0, 20.0);
            let col = smooth_core::color::Color::parse(hex).unwrap_or(c.accent);
            ui.p.circle(dot.cx(), dot.cy(), 6.8, col);
            if hex.is_empty() {
                ui.center("A", dot, 9.0, 600, smooth_core::color::rgb(0x101014));
            }
            let on = st.start_color_filter.as_deref() == Some(hex);
            if on {
                ui.p.ring(dot.cx(), dot.cy(), 9.2, 1.6, 1.0, c.text, c.text);
            }
            ui.spot(dot, if hex.is_empty() { tr("Automatic") } else { hex }, 10.0, Act::FolderSortColor(Some(hex.into()))).role = Role::Radio(on);
        }
    }
    for (ri, row) in f_list.chunks(COLS).enumerate() {
        for (ci, (f, r)) in row.iter().zip(a.cut_top(TILE).columns_dir(COLS, 0.0, rtl)).enumerate() {
            folder_tile(ui, r, ri * COLS + ci, f);
        }
    }
    ui.text(tr("Pinned"), a.cut_top(30.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    let pins = pinned(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for row in pins.chunks(COLS) {
        for (id, r) in row.iter().zip(a.cut_top(TILE).columns_dir(COLS, 0.0, rtl)) {
            tile(ui, r, id);
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns_dir(2, 6.0, rtl)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_start(8.0, rtl);
                ui.picture(&IconRef::File(path.clone()), r.cut_start(28.0, rtl).center(26.0, 26.0));
                r.cut_start(10.0, rtl);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    if !listed(st).is_empty() {
        ui.text(tr("All apps"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    for row in listed(st).chunks(COLS) {
        for (app, r) in row.iter().zip(a.cut_top(TILE).columns_dir(COLS, 0.0, rtl)) {
            tile(ui, r, &app.id);
        }
    }
    draw_drag_ghost(ui);
}

fn draw_drag_ghost(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(drag) = &st.start_drag else { return };
    let Some((gx, gy)) = drag.pos else { return };
    let g = rect(gx - 38.0, gy - 38.0, 76.0, 76.0);
    match &drag.kind {
        DragItem::App(id) => {
            let col = c.accent;
            ui.p.stroke(g.inset(-1.5, -1.5), 18.0, 3.0, col.alpha(0.32));
            ui.p.fill(g, 16.0, c.raised.alpha(0.75));
            ui.p.stroke(g, 16.0, 1.5, col.alpha(0.85));
            let key = st.cfg.bar.icons.get(id).map_or(id.as_str(), |s| s.as_str());
            ui.picture(&IconRef::App(key.into()), rect(g.cx() - 18.0, g.y + 10.0, 36.0, 36.0));
            ui.center(&st.app_name(id), rect(g.x + 4.0, g.bottom() - 24.0, g.w - 8.0, 18.0), 10.5, 600, c.text.alpha(0.9));
        }
        DragItem::Folder(fid) => {
            let Some(f) = folders(st).into_iter().find(|f| &f.id == fid) else { return };
            let col = smooth_core::color::Color::parse(&f.color).unwrap_or(c.accent);
            ui.p.stroke(g.inset(-1.5, -1.5), 18.0, 3.0, col.alpha(0.32));
            ui.p.fill(g, 16.0, c.raised.alpha(0.75));
            ui.p.stroke(g, 16.0, 1.5, col.alpha(0.85));
            let mini = rect(g.cx() - 18.0, g.y + 10.0, 36.0, 36.0);
            let cells = mini.columns(2, 2.0);
            for (k, app_id) in f.apps.iter().take(4).enumerate() {
                let cbox = rect(cells[k % 2].x, mini.y + (k / 2) as f32 * 18.0, 17.0, 17.0);
                let key = st.cfg.bar.icons.get(app_id).map_or(app_id.as_str(), |s| s.as_str());
                ui.picture(&IconRef::App(key.into()), cbox);
            }
            ui.center(&f.name, rect(g.x + 4.0, g.bottom() - 24.0, g.w - 8.0, 18.0), 10.5, 600, c.text.alpha(0.9));
        }
    }
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c, rtl) = (ui.st, ui.c, ui.rtl());
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_start(w, rtl);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_start(7.0, rtl);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_start(w, rtl), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_end(a.w * 0.4, rtl);
    a.cut_end(14.0, rtl);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_start(30.0, rtl).center(28.0, 28.0));
        r.cut_start(12.0, rtl);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        let kr = r.cut_end(w, rtl);
        if rtl {
            ui.text(h.kind, kr, 11.5, 400, c.faint);
        } else {
            ui.right(h.kind, kr, 11.5, 400, c.faint);
        }
        r.cut_end(8.0, rtl);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_start(10.0, rtl);
        ui.p.icon(*gl, r.cut_start(18.0, rtl), 14.0, if bad { c.bad } else { c.dim });
        r.cut_start(10.0, rtl);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}

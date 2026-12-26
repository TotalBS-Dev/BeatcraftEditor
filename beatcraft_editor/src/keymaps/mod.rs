pub mod keybind;
pub mod actions;
pub mod edit;

use std::any::TypeId;
use bitflags::bitflags;
use egui::{Color32, Event, Id, Modifiers, PointerButton, Response, Ui, Widget};
use keybinds::{Key, KeyInput, KeySeq, Match, Mods};
use parking_lot::RwLock;
use std::collections::{HashMap, HashSet};
use std::collections::hash_map::Entry;
use std::fmt::{Debug, Display, Formatter};
use std::hash::Hash;
use std::ops::{BitAnd, BitOr, Deref, DerefMut, Not};
use std::rc::Rc;
use std::sync::Arc;
use crate::editor::AppState;
use crate::data::DB_KEYMAP;
use crate::keymaps::keybind::KeyAction;

use crate::widgets::keycap::{Keycap, KeycapChord};
pub use edit::KeybindEdit;
use crate::editor::language::LANG;

/// Use bitwise operators to build: | & !
/// use check on the final object to check the built expression
#[derive(Clone, Debug, PartialEq)]
pub enum ContextCondition {
    Always,
    Ctx(&'static str),
    Or(Vec<Self>),
    And(Vec<Self>),
    Not(Box<Self>),
}

impl ContextCondition {
    pub fn check(&self, context: &[&str]) -> bool {
        self.eval(&|c| context.contains(&c))
    }

    fn eval(&self, active: &dyn Fn(&str) -> bool) -> bool {
        match self {
            Self::Always => true,
            Self::Ctx(c) => active(c),
            Self::Or(v) => v.iter().any(|c| c.eval(active)),
            Self::And(v) => v.iter().all(|c| c.eval(active)),
            Self::Not(s) => !s.eval(active),
        }
    }

    fn collect_names(&self, out: &mut Vec<&'static str>) {
        match self {
            Self::Always => {}
            Self::Ctx(c) => out.push(c),
            Self::Or(v) | Self::And(v) => v.iter().for_each(|c| c.collect_names(out)),
            Self::Not(s) => s.collect_names(out),
        }
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.overlaps_excluding(other, &[])
    }

    pub fn overlaps_excluding(&self, other: &Self, exclusive: &[Vec<&'static str>]) -> bool {
        let mut names = Vec::new();
        self.collect_names(&mut names);
        other.collect_names(&mut names);
        names.sort_unstable();
        names.dedup();
        if names.len() > 20 {
            return true;
        }
        (0u32..1 << names.len()).any(|mask| {
            let active = |n: &str| {
                names
                    .iter()
                    .position(|x| *x == n)
                    .is_some_and(|i| mask >> i & 1 == 1)
            };
            if exclusive
                .iter()
                .any(|g| g.iter().copied().filter(|c| active(c)).count() > 1)
            {
                return false;
            }
            self.eval(&active) && other.eval(&active)
        })
    }
}

impl<T: Into<Self>> BitAnd<T> for ContextCondition {
    type Output = Self;
    fn bitand(self, rhs: T) -> Self::Output {
        let rhs = rhs.into();
        if let Self::And(mut v) = self {
            if let Self::And(mut v2) = rhs {
                v.append(&mut v2);
            } else {
                v.push(rhs);
            }
            Self::And(v)
        } else if let Self::And(mut v) = rhs {
            v.push(self);
            Self::And(v)
        } else {
            Self::And(vec![self, rhs])
        }
    }
}

impl<T: Into<Self>> BitOr<T> for ContextCondition {
    type Output = Self;
    fn bitor(self, rhs: T) -> Self::Output {
        let rhs = rhs.into();
        if let Self::Or(mut v) = self {
            if let Self::Or(mut v2) = rhs {
                v.append(&mut v2);
            } else {
                v.push(rhs);
            }
            Self::Or(v)
        } else if let Self::Or(mut v) = rhs {
            v.push(self);
            Self::Or(v)
        } else {
            Self::Or(vec![self, rhs])
        }
    }
}

impl Not for ContextCondition {
    type Output = Self;
    fn not(self) -> Self::Output {
        if let Self::Not(s) = self {
            *s
        } else {
            Self::Not(Box::new(self))
        }
    }
}

impl Display for ContextCondition {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Always => write!(f, "always"),
            Self::Ctx(c) => write!(f, "<{}>", c),
            Self::And(a) => {
                write!(f, "(")?;
                for (i, c) in a.iter().enumerate() {
                    Display::fmt(&c, f)?;
                    if i < a.len() - 1 {
                        write!(f, " & ")?;
                    }
                }
                write!(f, ")")
            }
            Self::Or(a) => {
                write!(f, "(")?;
                for (i, c) in a.iter().enumerate() {
                    Display::fmt(&c, f)?;
                    if i < a.len() - 1 {
                        write!(f, " | ")?;
                    }
                }
                write!(f, ")")
            }
            Self::Not(c) => {
                write!(f, "!")?;
                Display::fmt(&c, f)
            }
        }
    }
}

impl From<&'static str> for ContextCondition {
    fn from(value: &'static str) -> Self {
        Self::Ctx(value)
    }
}

pub fn ctx(c: &'static str) -> ContextCondition {
    ContextCondition::Ctx(c)
}

pub const ALWAYS: ContextCondition = ContextCondition::Always;

trait ModConv {
    fn to_mods(&self) -> Mods;
}
impl ModConv for Modifiers {
    fn to_mods(&self) -> Mods {
        let mut out = Mods::NONE;
        if self.ctrl {
            out |= Mods::CTRL;
        }
        if self.alt {
            out |= Mods::ALT;
        }
        if self.shift {
            out |= Mods::SHIFT;
        }
        if self.mac_cmd {
            out |= Mods::CMD;
        }
        out
    }
}

const NAMED_KEYS: &[(egui::Key, Key)] = &[
    (egui::Key::ArrowUp, Key::Up),
    (egui::Key::ArrowDown, Key::Down),
    (egui::Key::ArrowLeft, Key::Left),
    (egui::Key::ArrowRight, Key::Right),
    (egui::Key::Enter, Key::Enter),
    (egui::Key::Backspace, Key::Backspace),
    (egui::Key::Delete, Key::Delete),
    (egui::Key::Home, Key::Home),
    (egui::Key::End, Key::End),
    (egui::Key::PageUp, Key::PageUp),
    (egui::Key::PageDown, Key::PageDown),
    (egui::Key::Escape, Key::Esc),
    (egui::Key::Tab, Key::Tab),
    (egui::Key::Insert, Key::Insert),
    (egui::Key::F1, Key::F1),
    (egui::Key::F2, Key::F2),
    (egui::Key::F3, Key::F3),
    (egui::Key::F4, Key::F4),
    (egui::Key::F5, Key::F5),
    (egui::Key::F6, Key::F6),
    (egui::Key::F7, Key::F7),
    (egui::Key::F8, Key::F8),
    (egui::Key::F9, Key::F9),
    (egui::Key::F10, Key::F10),
    (egui::Key::F11, Key::F11),
    (egui::Key::F12, Key::F12),
];

const KEY_NAMES: [(&str, &str); 9] = [
    ("MouseLeft", "\u{E011}"),
    ("MouseRight", "\u{E012}"),
    ("MouseMiddle", "\u{E013}"),
    ("Mouse4", "\u{E014}"),
    ("Mouse5", "\u{E015}"),
    ("ShiftKey", "\u{E001}"),
    ("CtrlKey", "\u{E002}"),
    ("AltKey", "\u{E003}"),
    ("CmdKey", "\u{E004}"),
];

pub fn parse_seq(s: &str) -> Result<KeySeq, <KeySeq as std::str::FromStr>::Err> {
    KEY_NAMES.iter().fold(s.to_owned(), |s, (name, c)| s.replace(name, c)).parse()
}

pub fn parse_keys(s: &str) -> KeySeq {
    parse_seq(s).unwrap_or_else(|e| panic!("invalid keybind {s:?}: {e}"))
}

pub fn seq_name(seq: &KeySeq) -> String {
    KEY_NAMES.iter().fold(seq.to_string(), |s, (name, c)| s.replace(c, name))
}

fn named_key(k: egui::Key) -> Option<Key> {
    NAMED_KEYS.iter().find(|(e, _)| *e == k).map(|(_, n)| *n)
}

fn to_egui_key(k: Key) -> Option<egui::Key> {
    match k {
        Key::Char(' ') => Some(egui::Key::Space),
        Key::Char(c) => egui::Key::from_name(&c.to_uppercase().to_string()),
        named => NAMED_KEYS
            .iter()
            .find(|(_, n)| *n == named)
            .map(|(e, _)| *e),
    }
}

fn key_char(key: egui::Key) -> Option<char> {
    if key == egui::Key::Space {
        return Some(' ');
    }
    let mut cs = key.symbol_or_name().chars();
    match (cs.next(), cs.next()) {
        (Some(c), None) => Some(c.to_ascii_lowercase()),
        _ => None,
    }
}

fn clipboard_mods() -> Mods {
    if cfg!(target_os = "macos") {
        Mods::CMD
    } else {
        Mods::CTRL
    }
}

pub fn key_input(event: &Event) -> Option<KeyInput> {
    match event {
        Event::Text(s) => {
            let mut chars = s.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if !c.is_control() => Some(KeyInput::new(c, Mods::NONE)),
                _ => None,
            }
        }
        Event::Copy => Some(KeyInput::new('c', clipboard_mods())),
        Event::Cut => Some(KeyInput::new('x', clipboard_mods())),
        Event::Paste(_) => Some(KeyInput::new('v', clipboard_mods())),
        Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => {
            let mods = modifiers.to_mods();
            if let Some(named) = named_key(*key) {
                return Some(KeyInput::new(named, mods));
            }
            if !mods.intersects(Mods::CTRL | Mods::ALT | Mods::CMD) {
                return None;
            }
            let c = key_char(*key)?;
            let c = if mods.contains(Mods::SHIFT) {
                c.to_ascii_uppercase()
            } else {
                c
            };
            Some(KeyInput::new(c, mods))
        }
        Event::PointerButton { button, pressed: true, modifiers, .. } => mouse_input(*button, *modifiers),
        _ => None,
    }
}

fn event_input(event: &Event, repeat_chars: &[char]) -> Option<(KeyInput, bool)> {
    let input = key_input(event)?;
    let repeat = match event {
        Event::Key { repeat, .. } => *repeat,
        Event::Text(s) => s
            .chars()
            .next()
            .is_some_and(|c| repeat_chars.contains(&c.to_ascii_lowercase())),
        _ => false,
    };
    Some((input, repeat))
}

const MOUSE_KEYS: [(PointerButton, char, &str); 5] = [
    (PointerButton::Primary, '\u{E011}', "Mouse Left"),
    (PointerButton::Secondary, '\u{E012}', "Mouse Right"),
    (PointerButton::Middle, '\u{E013}', "Mouse Middle"),
    (PointerButton::Extra1, '\u{E014}', "Mouse 4"),
    (PointerButton::Extra2, '\u{E015}', "Mouse 5"),
];

fn mouse_entry(k: Key) -> Option<(PointerButton, &'static str)> {
    let Key::Char(c) = k else { return None; };
    MOUSE_KEYS.iter()
        .find_map(
            |(b, x, l)| (*x == c).then(|| (*b, *l))
        )
}

const MOD_KEYS: [(Mods, char); 4] = [
    (Mods::SHIFT, '\u{E001}'),
    (Mods::CTRL, '\u{E002}'),
    (Mods::ALT, '\u{E003}'),
    (Mods::CMD, '\u{E004}'),
];

pub fn mod_key(m: Mods) -> Option<KeyInput> {
    MOD_KEYS
        .iter()
        .find(|(x, _)| *x == m)
        .map(|(_, c)| KeyInput::new(*c, Mods::NONE))
}

pub fn key_as_mod(k: Key) -> Option<Mods> {
    match k {
        Key::Char(c) => MOD_KEYS.iter().find(|(_, x)| *x == c).map(|(m, _)| *m),
        _ => None,
    }
}

fn types_text(input: KeyInput) -> bool {
    mouse_entry(input.key()).is_none()
        && !input.mods().intersects(Mods::CTRL | Mods::ALT | Mods::CMD)
}

fn input_down(i: &egui::InputState, input: KeyInput, text_safe: bool, held_keys: &HashSet<egui::Key>, held_buttons: &[PointerButton]) -> bool {
    if let Some(m) = key_as_mod(input.key()) {
        return i.modifiers.to_mods().contains(m);
    }
    let mut want = input.mods();
    if text_safe && types_text(input) && !want.intersects(Mods::CTRL | Mods::ALT | Mods::CMD) {
        return false;
    }
    if matches!(input.key(), Key::Char(c) if c.is_uppercase()) {
        want |= Mods::SHIFT;
    }
    let mut have = i.modifiers.to_mods();
    for m in [Mods::SHIFT, Mods::ALT] {
        if !want.contains(m) {
            have.remove(m);
        }
    }
    have == want && match mouse_entry(input.key()) {
        Some((button, _)) => held_buttons.contains(&button),
        None => to_egui_key(input.key()).is_some_and(|k| held_keys.contains(&k)),
    }
}

/// Name of the context `poll` keeps in sync with egui's keyboard focus.
pub const TEXT_FOCUS: &str = "text_focus";

fn recording_id() -> Id {
    Id::unique("keymap::recording")
}

#[derive(Debug, Clone, Default)]
pub struct KeymapContext(Vec<&'static str>);

impl Deref for KeymapContext {
    type Target = Vec<&'static str>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for KeymapContext {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Debug)]
pub struct KeymapSystem {
    context: Arc<RwLock<KeymapContext>>,
    keymaps: HashMap<TypeId, Keymap>,
    /// Groups of contexts that can never be active together (used by conflict checks).
    exclusive: Vec<Vec<&'static str>>,
    /// What happened to each bind this frame. Rebuilt by `poll`.
    triggered: HashMap<TypeId, (KeyState, Mods)>,
    /// Single-key binds that were held last frame (for release detection).
    was_down: HashSet<TypeId>,
    held_keys: HashSet<egui::Key>,
    held_buttons: Vec<PointerButton>,
    /// Keys typed so far in an unfinished sequence.
    pending: Vec<KeyInput>,
    /// Binds that match `pending` exactly but could still become longer ones.
    deferred: Vec<(TypeId, Mods)>,
    deadline: Option<f64>,

    recording_frame: bool,
    text_focus_frame: bool,

    /// Seconds allowed between keys of a sequence.
    pub timeout: f64,
    /// While a text field has focus, ignore binds without Ctrl/Alt/Cmd.
    pub text_safe: bool,
}

#[derive(Debug)]
struct Keymap {
    action: Box<dyn KeyAction>,
    condition: ContextCondition,
    keybinds: Vec<KeySeq>,
}

bitflags! {
    #[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
    pub struct KeyState: u8 {
        const NONE      = 0b0000;
        const PRESSED   = 0b0001;
        const UNPRESSED = 0b0010;
        const HELD      = 0b0100;
        const DOWN      = 0b1000;
    }
}

impl Default for KeymapSystem {
    fn default() -> Self {
        Self {
            context: Default::default(),
            keymaps: Default::default(),
            exclusive: Default::default(),
            triggered: Default::default(),
            was_down: Default::default(),
            held_keys: Default::default(),
            held_buttons: Default::default(),
            pending: Default::default(),
            deferred: Default::default(),
            deadline: None,
            recording_frame: false,
            text_focus_frame: false,
            timeout: 1.0,
            text_safe: true,
        }
    }
}

fn seqs_clash(a: &KeySeq, b: &KeySeq) -> bool {
    a.match_to(b.as_slice()) != Match::Unmatch || b.match_to(a.as_slice()) != Match::Unmatch
}

impl KeymapSystem {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clone_context_ref(&self) -> Arc<RwLock<KeymapContext>> {
        Arc::clone(&self.context)
    }

    fn description(&self, name: &str) -> String {
        self.get_keymap(name)
            .map(|km| LANG.get(&format!("{}.description", km.action.translation_key())))
            .unwrap_or_default()
    }

    pub fn register_keybind<K>(&mut self, action: K)
    where
        K: KeyAction,
    {
        let id = TypeId::of::<K>();

        match self.keymaps.entry(id) {
            Entry::Vacant(e) => {
                let condition = action.condition();
                let keybinds = action.default_keys();
                e.insert(Keymap {
                    action: Box::new(action),
                    condition,
                    keybinds,
                });
            }
            Entry::Occupied(_) => {
                tracing::warn!(target: DB_KEYMAP, name=action.name(), "double-registered keybind, replacing sequences")
            }
        }
    }

    pub fn update_keybind(&mut self, name: &str, keybinds: Vec<KeySeq>) {
        if let Some(k) = self.keymaps
            .iter_mut()
            .find_map(|(_, k)| (k.action.name() == name).then_some(&mut k.keybinds))
        {
            *k = keybinds;
        } else {
            tracing::warn!(target: DB_KEYMAP, ?name, ?keybinds, "Cannot assign key sequences to unregistered keybind");
        }
    }

    pub fn update_from_map(&mut self, map: HashMap<String, Vec<String>>) {
        for (name, values) in map {
            let seqs: Vec<KeySeq> = values
                .iter()
                .filter_map(|s| {
                    parse_seq(s)
                        .inspect_err(|_| tracing::warn!(target: DB_KEYMAP, ?name, ?s, "invalid key sequence"))
                        .ok()
                })
                .collect();
            if values.is_empty() || !seqs.is_empty() {
                self.update_keybind(&name, seqs);
            }
        }
    }

    pub fn get_map(&self) -> HashMap<String, Vec<String>> {
        self.keymaps
            .values()
            .filter(|km| !km.action.is_hidden())
            .map(|km| (km.action.name().to_string(), km.keybinds.iter().map(seq_name).collect()))
            .collect()
    }

    pub fn get_sequences(&self, name: &str) -> Option<&[KeySeq]> {
        self.keymaps
            .iter()
            .find_map(
                |(_, k)| (k.action.name() == name)
                    .then_some(k.keybinds.as_slice())
            )
    }

    pub fn get_sequence_string(
        &self,
        name: &'static str,
        sequence_separator: &'static str,
    ) -> Option<String> {
        let maps = self.get_sequences(name)?;
        Some(
            maps.iter()
                .map(seq_name)
                .collect::<Vec<_>>()
                .join(sequence_separator),
        )
    }

    pub fn get_sequence_string2(
        &self,
        name: &'static str,
        sequence_separator: &'static str,
    ) -> String {
        if let Some(out) = self.get_sequence_string(name, sequence_separator) {
            out
        } else {
            tracing::warn!(target: DB_KEYMAP, ?name, "Keybind not registered");
            format!("<invalid: {name}>")
        }
    }


    /// Declares contexts that can never be active at the same time.
    /// Conflict checks ignore any combination containing two of them.
    pub fn exclusive(&mut self, group: &[&'static str]) {
        self.exclusive.push(group.to_vec());
    }

    fn get_keymap(&self, name: &str) -> Option<&Keymap> {
        self.keymaps.iter().find_map(|(_, keymap)| (keymap.action.name() == name).then_some(keymap))
    }

    pub fn get_conflicts(&self, name: &'static str) -> Option<Vec<&'static str>> {
        let base = self.get_keymap(name)?;
        let mut out = Vec::with_capacity(16);

        for (_, km) in self.keymaps.iter() {
            if name == km.action.name() {
                continue;
            }
            if !base
                .condition
                .overlaps_excluding(&km.condition, &self.exclusive)
            {
                continue;
            }
            let clash = base
                .keybinds
                .iter()
                .any(|a| km.keybinds.iter().any(|b| seqs_clash(a, b)));
            if clash {
                out.push(km.action.name());
            }
        }

        if out.is_empty() { None } else { Some(out) }
    }

    pub fn get_seq_conflicts(&self, name: &'static str, seq: &KeySeq) -> Vec<&'static str> {
        let Some(base) = self.get_keymap(name) else {
            return Vec::new();
        };
        self.keymaps
            .iter()
            .filter_map(|(_, other)| {
                let name2 = other.action.name();
                (name2 != name)
                    .then_some((name2, other))
            })
            .filter(|(_, km)| km.keybinds.iter().any(|b| seqs_clash(seq, b)))
            .filter(|(_, km)| {
                base.condition
                    .overlaps_excluding(&km.condition, &self.exclusive)
            })
            .map(|(other, _)| other)
            .collect()
    }
    
    /// pushes a new context to the stack.
    pub fn push_ctx(&mut self, ctx: &'static str) {
        let mut context = self.context.write();
        if !context.contains(&ctx) {
            for g in self.exclusive.iter().filter(|g| g.contains(&ctx)) {
                if let Some(clash) = g.iter().find(|o| **o != ctx && context.contains(*o)) {
                    tracing::warn!(target: DB_KEYMAP, ?ctx, ?clash, "pushed a context that is declared exclusive with an active one");
                }
            }
            context.push(ctx);
        }
    }

    pub fn poll_events(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.triggered.clear();
        let now = raw_input.time.unwrap_or_else(|| ctx.input(|i| i.time));

        for ev in &raw_input.events {
            match ev {
                Event::Key { key, pressed, .. } => {
                    if *pressed { self.held_keys.insert(*key); }
                    else { self.held_keys.remove(key); }
                }
                Event::PointerButton { button, pressed, .. } => {
                    self.held_buttons.retain(|b| b != button);
                    if *pressed { self.held_buttons.push(*button); }
                }
                Event::WindowFocused(false) => {
                    self.held_keys.clear();
                    self.held_buttons.clear();
                }
                _ => {}
            }
        }

        let recording = ctx
            .data(|d| d.get_temp::<f64>(recording_id()))
            .is_some_and(|t| now - t < 0.5);
        if recording {
            self.reset_sequence();
            self.was_down.clear();
            self.recording_frame = true;
            return;
        }
        self.recording_frame = false;

        let text_focus = ctx.egui_wants_keyboard_input();
        if text_focus {
            self.push_ctx(TEXT_FOCUS);
        }
        let text_safe = self.text_safe && text_focus;
        self.text_focus_frame = text_safe;

        self.tick(now);

        let repeat_chars: Vec<char> = raw_input
            .events
            .iter()
            .filter_map(|ev| match ev {
                Event::Key {
                    key,
                    pressed: true,
                    repeat: true,
                    ..
                } => key_char(*key),
                _ => None,
            })
            .collect();

        raw_input.events.retain(|ev| {
            if text_focus && matches!(ev, Event::Copy | Event::Cut | Event::Paste(_)) {
                return true;
            }
            let is_tab = matches!(
                ev,
                Event::Key {
                    key: egui::Key::Tab,
                    pressed: true,
                    ..
                }
            );
            let consumed = match event_input(ev, &repeat_chars) {
                Some((input, repeat)) => {
                    if text_safe && types_text(input) && !input.mods().intersects(Mods::CTRL | Mods::ALT | Mods::CMD) {
                        false
                    } else {
                        self.feed(input, repeat, now)
                    }
                }
                None => false,
            };
            let passthrough = matches!(
                ev,
                Event::PointerButton { button: PointerButton::Primary | PointerButton::Secondary, .. }
            );
            !((consumed && !passthrough) || (is_tab && !text_focus))
        });
    }

    pub fn poll_held(&mut self, ctx: &egui::Context) {
        if self.recording_frame {
            return;
        }
        let text_safe = self.text_focus_frame;

        let mods = ctx.input(|i| i.modifiers.to_mods());
        let down_now: HashMap<TypeId, bool> = ctx.input(|i| {
            self.keymaps
                .iter()
                .filter_map(|(id, km)| {
                    let mut hit = false;
                    let mut via_mod = false;
                    for seq in &km.keybinds {
                        if let [input] = seq.as_slice()
                            && input_down(i, *input, text_safe, &self.held_keys, &self.held_buttons)
                        {
                            hit = true;
                            via_mod |= key_as_mod(input.key()).is_some();
                        }
                    }
                    hit.then_some((*id, via_mod))
                })
                .collect()
        });
        for (id, via_mod) in &down_now {
            self.trigger(*id, KeyState::DOWN, mods);
            if *via_mod && !self.was_down.contains(id) {
                self.trigger(*id, KeyState::PRESSED, mods);
            }
        }
        let released: Vec<TypeId> = self
            .was_down
            .iter()
            .filter(|n| !down_now.contains_key(*n))
            .copied()
            .collect();
        for id in released {
            self.trigger(id, KeyState::UNPRESSED, mods);
        }
        self.was_down = down_now.keys().copied().collect();
    }

    pub fn mark_recording(ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        ctx.data_mut(|d| d.insert_temp(recording_id(), now));
    }

    pub fn is_active(&self, name: &'static str) -> bool {
        self.get_keymap(name)
            .is_some_and(|km| km.condition.check(&self.context.read()))
    }

    /// Call once at the end of each frame, after `poll_held`.
    pub fn check_keys(&self, app_state: &AppState) {
        let fired: Vec<_> = {
            let context = self.context.read();
            self.triggered
                .iter()
                .filter_map(|(id, &(state, mods))| {
                    let km = self.keymaps.get(id)?;
                    km.condition
                        .check(&context)
                        .then_some((&km.action, state, mods))
                })
                .collect()
        };

        for (action, state, mods) in fired {
            if state.contains(KeyState::PRESSED) {
                action.on_press(mods, app_state);
            }
            if state.intersects(KeyState::PRESSED | KeyState::HELD) {
                action.on_press_or_repeat(mods, app_state);
            }
            if state.contains(KeyState::DOWN) {
                action.on_held(mods, app_state);
            }
            if state.contains(KeyState::UNPRESSED) {
                action.on_release(mods, app_state);
            }
        }

        // Contexts are rebuilt every frame.
        self.context.write().clear();
    }

    fn trigger(&mut self, id: TypeId, action: KeyState, mods: Mods) {
        tracing::trace!(target: DB_KEYMAP, ?id, ?action, "key triggered");
        let entry = self.triggered.entry(id).or_insert((KeyState::NONE, mods));
        entry.0 |= action;
        entry.1 = mods;
    }

    fn flush_deferred(&mut self) {
        for (id, mods) in std::mem::take(&mut self.deferred) {
            self.trigger(id, KeyState::PRESSED, mods);
        }
    }

    fn reset_sequence(&mut self) {
        self.pending.clear();
        self.deferred.clear();
        self.deadline = None;
    }

    fn tick(&mut self, now: f64) {
        if self.deadline.is_some_and(|d| now >= d) {
            self.flush_deferred();
            self.reset_sequence();
        }
    }

    fn pending_string(&self) -> String {
        self.pending
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn feed(&mut self, input: KeyInput, repeat: bool, now: f64) -> bool {
        if repeat {
            tracing::trace!(target: DB_KEYMAP, key = %input, "key repeat");
            let hits: Vec<TypeId> = self
                .keymaps
                .iter()
                .filter(|(_, km)| km.keybinds.iter().any(|s| s.as_slice() == [input]))
                .map(|(id, _)| *id)
                .collect();
            let consumed = !hits.is_empty();
            for id in hits {
                self.trigger(id, KeyState::HELD, input.mods());
            }
            return consumed;
        }

        self.pending.push(input);
        tracing::trace!(
            target: DB_KEYMAP,
            key = %input,
            sequence = %self.pending_string(),
            context = ?*self.context.read(),
            "new key pressed"
        );
        if self.step(now) {
            return true;
        }
        if self.pending.len() > 1 {
            self.flush_deferred();
            self.reset_sequence();
            self.pending.push(input);
            tracing::trace!(target: DB_KEYMAP, sequence = %self.pending_string(), "sequence broken, retrying key as a fresh sequence");
            if self.step(now) {
                return true;
            }
        }
        self.reset_sequence();
        false
    }

    fn step(&mut self, now: f64) -> bool {
        let mut exact: Vec<TypeId> = Vec::new();
        let mut longer = false;
        for (id, km) in &self.keymaps {
            for seq in &km.keybinds {
                match seq.match_to(&self.pending) {
                    Match::Matched => {
                        if !exact.contains(id) {
                            exact.push(*id);
                        }
                    }
                    Match::Prefix => longer = true,
                    Match::Unmatch => {}
                }
            }
        }

        let mods = self.pending.last().map_or(Mods::NONE, |k| k.mods());
        match (exact.is_empty(), longer) {
            (false, false) => {
                for id in exact {
                    self.trigger(id, KeyState::PRESSED, mods);
                }
                self.reset_sequence();
                true
            }
            (false, true) => {
                self.deferred = exact.into_iter().map(|id| (id, mods)).collect();
                self.deadline = Some(now + self.timeout);
                true
            }
            (true, true) => {
                self.deferred.clear();
                self.deadline = Some(now + self.timeout);
                true
            }
            (true, false) => false,
        }
    }

    pub fn seq_edit(&mut self, ui: &mut Ui, name: &'static str) -> Response {
        let hint = self.description(name);
        self.edit_row(ui, name, |ui, seqs, conflicts| {
            ui.add(KeybindEdit::new(name, seqs).conflicts(conflicts).hint(hint))
        })
    }

    pub fn single_edit(&mut self, ui: &mut Ui, name: &'static str) -> Response {
        let hint = self.description(name);
        self.edit_row(ui, name, |ui, seqs, conflicts| {
            ui.add(KeybindEdit::new(name, seqs).single().conflicts(conflicts).hint(hint))
        })
    }

    fn edit_row(
        &mut self,
        ui: &mut Ui,
        name: &'static str,
        edit: impl FnOnce(&mut Ui, &mut Vec<KeySeq>, Vec<Vec<String>>) -> Response,
    ) -> Response {
        let Some(current) = self.get_sequences(name) else {
            tracing::warn!(target: DB_KEYMAP, ?name, "Keybind not registered");
            let color = ui.visuals().error_fg_color;
            return ui.colored_label(color, format!("<invalid: {name}>"));
        };
        let mut seqs = current.to_vec();
        let conflicts: Vec<Vec<String>> = seqs
            .iter()
            .map(|s| {
                self.get_seq_conflicts(name, s)
                    .into_iter()
                    .map(String::from)
                    .collect()
            })
            .collect();

        let response = edit(ui, &mut seqs, conflicts);
        if response.changed() {
            self.update_keybind(name, seqs);
        }
        response
    }
}

fn mod_labels(mods: Mods) -> Vec<&'static str> {
    let mut v = Vec::new();
    for (m, mac, other) in [
        (Mods::CTRL, "\u{2303}", "Ctrl"),
        (Mods::ALT, "\u{2325}", "Alt"),
        (Mods::SHIFT, "\u{21E7}", "Shift"),
        (Mods::CMD, "\u{2318}", "Cmd"),
        (Mods::WIN, "\u{229E}", "Win"),
    ] {
        if mods.contains(m) {
            v.push(if cfg!(target_os = "macos") {
                mac
            } else {
                other
            });
        }
    }
    v
}

fn key_label(key: Key) -> (String, bool) {
    if let Some(m) = key_as_mod(key) {
        return (mod_labels(m).join(""), false);
    }
    if let Some((_, label)) = mouse_entry(key) {
        return (label.into(), false)
    }
    match key {
        Key::Up => ("\u{2191}".into(), false),
        Key::Down => ("\u{2193}".into(), false),
        Key::Left => ("\u{2190}".into(), false),
        Key::Right => ("\u{2192}".into(), false),
        Key::Char(' ') => ("Space".into(), false),
        Key::Char(c) if c.is_alphabetic() => (c.to_uppercase().to_string(), c.is_uppercase()),
        other => (other.to_string(), false),
    }
}

impl From<KeyInput> for KeycapChord {
    fn from(input: KeyInput) -> Self {
        let (label, implies_shift) = key_label(input.key());
        let mut mods = input.mods();
        if implies_shift {
            mods |= Mods::SHIFT;
        }
        let caps = mod_labels(mods)
            .into_iter()
            .map(Keycap::new)
            .chain([Keycap::new(label)]);
        KeycapChord::new(caps).separator((!cfg!(target_os = "macos")).then_some("+"))
    }
}

fn mouse_input(button: PointerButton, modifiers: Modifiers) -> Option<KeyInput> {
    let (_, c, _) = MOUSE_KEYS.iter().find(|(b, _, _)| *b == button)?;
    Some(KeyInput::new(*c, modifiers.to_mods()))
}

fn recorded_input(ev: &Event, area: Option<egui::Rect>) -> Option<KeyInput> {
    match ev {
        Event::PointerButton {
            button: button @ (PointerButton::Primary | PointerButton::Secondary),
            pos, pressed, modifiers,
        } => (!pressed && area.is_some_and(|r| r.contains(*pos)))
            .then(|| mouse_input(*button, *modifiers))
            .flatten(),
        _ => key_input(ev),
    }
}

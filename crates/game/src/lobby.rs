//! Who plays what: the rules of the fighter select screen, without any drawing.

use crate::devices::{Devices, Source};
use input::{KeyboardSeat, Menu, MenuSet};
use sim::MAX_FIGHTERS;

pub const PALETTES: u8 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seat {
    #[default]
    Closed,
    Human(Source),
    Cpu(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Seat,
    Fighter,
    Colour,
}

const ROWS: [Row; 3] = [Row::Seat, Row::Fighter, Row::Colour];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slot {
    pub seat: Seat,
    pub fighter: u8,
    pub palette: u8,
    pub ready: bool,
}

impl Slot {
    pub fn is_open(&self) -> bool {
        self.seat != Seat::Closed
    }
}

/// The part of the screen one device is changing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hand {
    pub source: Source,
    pub slot: usize,
    pub row: Row,
    /// Has pressed something. The first hand may belong to a device nobody holds.
    pub used: bool,
}

#[derive(Clone, Debug)]
pub struct Lobby {
    pub slots: [Slot; MAX_FIGHTERS],
    pub hands: Vec<Hand>,
    fighters: u8,
    /// Pigment of each palette of each fighter, so two players never look alike, even with different fighters.
    pigments: Vec<[u8; PALETTES as usize]>,
    /// One human and one dummy, nobody else.
    pub training: bool,
}

/// What the screen has to do after a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Nothing,
    Moved,
    Confirmed,
    /// A player is ready with this fighter.
    Picked(u8),
    Undone,
    /// Everyone is ready and someone asked to go on.
    Start,
    /// The first player wants to leave the screen.
    Leave,
}

impl Lobby {
    /// The device that opened the screen takes the first slot, against a CPU.
    pub fn new(source: Source, pigments: Vec<[u8; PALETTES as usize]>, training: bool) -> Lobby {
        let fighters = pigments.len().clamp(1, usize::from(u8::MAX)) as u8;
        let mut slots = [Slot::default(); MAX_FIGHTERS];
        slots[0].seat = Seat::Human(source);
        slots[1] = Slot { seat: Seat::Cpu(5), fighter: 1 % fighters, ..Slot::default() };
        for (i, slot) in slots.iter_mut().enumerate().skip(2) {
            slot.fighter = i as u8 % fighters;
        }
        let mut lobby = Lobby {
            slots,
            hands: vec![Hand { source, slot: 0, row: Row::Fighter, used: false }],
            fighters,
            pigments,
            training,
        };
        for i in 0..MAX_FIGHTERS {
            lobby.slots[i].palette = lobby.free_palette(i, 0, 1);
        }
        lobby
    }

    /// Coming back from a match: same fighters, nobody ready.
    pub fn reopen(&mut self) {
        for slot in &mut self.slots {
            slot.ready = false;
        }
    }

    pub fn open_slots(&self) -> usize {
        self.slots.iter().filter(|s| s.is_open()).count()
    }

    pub fn everyone_ready(&self) -> bool {
        self.open_slots() >= 2 && self.slots.iter().all(|s| s.ready || !matches!(s.seat, Seat::Human(_)))
    }

    fn slot_of(&self, source: Source) -> Option<usize> {
        self.slots.iter().position(|s| s.seat == Seat::Human(source))
    }

    fn pigment(&self, fighter: u8, palette: u8) -> Option<u8> {
        self.pigments.get(usize::from(fighter)).map(|p| p[usize::from(palette % PALETTES)])
    }

    /// Nearest palette from `start` in `direction` whose pigment no other slot uses.
    fn free_palette(&self, slot: usize, start: u8, direction: i8) -> u8 {
        let mine = self.slots[slot].fighter;
        let taken = |p: u8| {
            let used = |s: &Slot| self.pigment(s.fighter, s.palette) == self.pigment(mine, p);
            self.slots.iter().enumerate().any(|(i, s)| i != slot && s.is_open() && used(s))
        };
        let step =
            |n: u8| (i32::from(start) + i32::from(n) * i32::from(direction)).rem_euclid(i32::from(PALETTES)) as u8;
        (0..PALETTES).map(step).find(|p| !taken(*p)).unwrap_or(start % PALETTES)
    }

    /// Removes players whose controller was unplugged.
    pub fn drop_missing(&mut self, devices: &Devices) {
        for i in 0..self.hands.len() {
            let source = self.hands[i].source;
            if !devices.is_connected(source)
                && let Some(slot) = self.slot_of(source)
            {
                self.slots[slot] = Slot { seat: Seat::Closed, ready: false, ..self.slots[slot] };
            }
        }
        self.hands.retain(|h| devices.is_connected(h.source));
    }

    /// True while two players share the keyboard.
    pub fn splits_keyboard(&self) -> bool {
        self.slots.iter().any(|s| matches!(s.seat, Seat::Human(Source::Keys(KeyboardSeat::Left | KeyboardSeat::Right))))
    }

    /// With a split keyboard the whole one no longer exists, and the other way round.
    fn speaks(&self, source: Source) -> bool {
        match source {
            Source::Keys(KeyboardSeat::Alone) => !self.splits_keyboard(),
            Source::Keys(_) => self.splits_keyboard(),
            Source::Pad(_) => true,
        }
    }

    /// The device the prompts describe: the last one used, unless it is the part of the keyboard nobody plays with.
    pub fn guide(&self, last: Source) -> Source {
        let keys = || self.hands.iter().map(|h| h.source).find(|s| matches!(s, Source::Keys(_)));
        if self.speaks(last) { last } else { keys().unwrap_or(last) }
    }

    pub fn press(&mut self, source: Source, menu: MenuSet) -> Reply {
        if menu.is_empty() {
            return Reply::Nothing;
        }
        if !self.speaks(source) {
            // Neither half has Escape, but it still goes back.
            let keys = self.hands.iter().position(|h| matches!(h.source, Source::Keys(_)));
            let whole = source == Source::Keys(KeyboardSeat::Alone);
            return keys.filter(|_| whole && menu.has(Menu::Cancel)).map_or(Reply::Nothing, |hand| self.cancel(hand));
        }
        match self.hands.iter().position(|h| h.source == source) {
            Some(hand) => self.edit(hand, menu),
            None if menu.has(Menu::Confirm) || menu.has(Menu::Start) => self.join(source),
            None if menu.has(Menu::Cancel) && self.hands.first().is_none_or(|h| !h.used) => Reply::Leave,
            None => Reply::Nothing,
        }
    }

    fn join(&mut self, source: Source) -> Reply {
        let limit = if self.training { 1 } else { MAX_FIGHTERS };
        let free = self.slots[..limit]
            .iter()
            .position(|s| s.seat == Seat::Closed)
            .or_else(|| self.slots[..limit].iter().position(|s| matches!(s.seat, Seat::Cpu(_))));
        let Some(slot) = free else { return Reply::Nothing };
        self.slots[slot].seat = Seat::Human(source);
        self.slots[slot].ready = false;
        self.slots[slot].palette = self.free_palette(slot, self.slots[slot].palette, 1);
        for hand in &mut self.hands {
            if hand.slot == slot {
                // Someone was setting up this CPU: back to their own slot.
                let own = self.slots.iter().position(|s| s.seat == Seat::Human(hand.source));
                (hand.slot, hand.row) = (own.unwrap_or(0), Row::Fighter);
            }
        }
        self.hands.push(Hand { source, slot, row: Row::Fighter, used: false });
        Reply::Confirmed
    }

    fn edit(&mut self, hand: usize, menu: MenuSet) -> Reply {
        self.hands[hand].used = true;
        let Hand { source, slot, row, .. } = self.hands[hand];
        let own = self.slots[slot].seat == Seat::Human(source);
        let locked = own && self.slots[slot].ready;
        if menu.has(Menu::Cancel) {
            return self.cancel(hand);
        }
        if menu.has(Menu::Start) && self.everyone_ready() {
            return Reply::Start;
        }
        if menu.has(Menu::Confirm) || menu.has(Menu::Start) {
            if !own {
                if self.slots[slot].is_open() {
                    self.go_home(hand);
                } else {
                    self.change(hand, 1);
                }
                return Reply::Confirmed;
            }
            if locked {
                return if self.everyone_ready() { Reply::Start } else { Reply::Nothing };
            }
            self.slots[slot].ready = true;
            return Reply::Picked(self.slots[slot].fighter);
        }
        for (item, step) in [(Menu::Previous, MAX_FIGHTERS - 1), (Menu::Next, 1)] {
            if menu.has(item) {
                return self.hop(hand, step);
            }
        }
        if locked {
            return Reply::Nothing;
        }
        if menu.has(Menu::Up) || menu.has(Menu::Down) {
            let step = if menu.has(Menu::Down) { 1 } else { ROWS.len() - 1 };
            let at = ROWS.iter().position(|r| *r == row).unwrap_or(0);
            self.hands[hand].row = ROWS[(at + step) % ROWS.len()];
            return Reply::Moved;
        }
        if menu.has(Menu::Left) || menu.has(Menu::Right) {
            let direction = if menu.has(Menu::Right) { 1 } else { -1 };
            return if self.change(hand, direction) { Reply::Moved } else { Reply::Nothing };
        }
        Reply::Nothing
    }

    fn go_home(&mut self, hand: usize) {
        let source = self.hands[hand].source;
        if let Some(own) = self.slot_of(source) {
            (self.hands[hand].slot, self.hands[hand].row) = (own, Row::Fighter);
        }
    }

    fn cancel(&mut self, hand: usize) -> Reply {
        let Hand { source, slot, .. } = self.hands[hand];
        if self.slots[slot].seat != Seat::Human(source) {
            self.go_home(hand);
            return Reply::Undone;
        }
        if self.slots[slot].ready {
            self.slots[slot].ready = false;
            return Reply::Undone;
        }
        if hand == 0 {
            return Reply::Leave;
        }
        self.slots[slot].seat = Seat::Closed;
        self.hands.remove(hand);
        Reply::Undone
    }

    /// Moves to the next slot that is not another player's.
    fn hop(&mut self, hand: usize, step: usize) -> Reply {
        let Hand { source, slot, .. } = self.hands[hand];
        let limit = if self.training { 2 } else { MAX_FIGHTERS };
        let mut at = slot;
        loop {
            at = (at + step) % MAX_FIGHTERS;
            if at == slot {
                return Reply::Nothing;
            }
            let free = match self.slots[at].seat {
                Seat::Human(other) => other == source,
                _ => at < limit,
            };
            if free {
                self.hands[hand].slot = at;
                self.hands[hand].row = if self.slots[at].is_open() { Row::Fighter } else { Row::Seat };
                return Reply::Moved;
            }
        }
    }

    fn change(&mut self, hand: usize, direction: i8) -> bool {
        let Hand { source, slot, row, .. } = self.hands[hand];
        let own = self.slots[slot].seat == Seat::Human(source);
        let step = |value: u8, count: u8| (i32::from(value) + i32::from(direction)).rem_euclid(i32::from(count)) as u8;
        match row {
            Row::Seat if own => return self.change_keyboard_seat(hand, direction),
            Row::Seat => {
                // Closed, then CPU 1 to 9. The training dummy cannot leave.
                let level = match self.slots[slot].seat {
                    Seat::Cpu(level) => level,
                    _ => 0,
                };
                let next = if self.training { step(level - 1, 9) + 1 } else { step(level, 10) };
                self.slots[slot].seat = if next == 0 { Seat::Closed } else { Seat::Cpu(next) };
                self.slots[slot].palette = self.free_palette(slot, self.slots[slot].palette, 1);
            }
            Row::Fighter if self.slots[slot].is_open() && self.fighters > 1 => {
                self.slots[slot].fighter = step(self.slots[slot].fighter, self.fighters);
                self.slots[slot].palette = self.free_palette(slot, self.slots[slot].palette, 1);
            }
            Row::Colour if self.slots[slot].is_open() => {
                let start = step(self.slots[slot].palette, PALETTES);
                self.slots[slot].palette = self.free_palette(slot, start, direction);
            }
            _ => return false,
        }
        true
    }

    /// Whole keyboard, left half, right half. Splitting frees the other half for a second player.
    fn change_keyboard_seat(&mut self, hand: usize, direction: i8) -> bool {
        const SEATS: [KeyboardSeat; 3] = [KeyboardSeat::Alone, KeyboardSeat::Left, KeyboardSeat::Right];
        let Hand { source: Source::Keys(seat), slot, .. } = self.hands[hand] else { return false };
        let at = SEATS.iter().position(|s| *s == seat).unwrap_or(0) as i8;
        let other_half_taken =
            self.hands.iter().enumerate().any(|(i, h)| i != hand && matches!(h.source, Source::Keys(_)));
        if other_half_taken || self.training {
            return false;
        }
        let next = Source::Keys(SEATS[(at + direction).rem_euclid(3) as usize]);
        self.hands[hand].source = next;
        self.slots[slot].seat = Seat::Human(next);
        true
    }

    /// The open slots in order, as the simulation wants them: no holes.
    pub fn players(&self) -> Vec<(usize, Slot)> {
        self.slots.iter().copied().enumerate().filter(|(_, s)| s.is_open()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use input::{Bindings, Key, KeyState, PadButton, PadState, PadStyle};

    /// Two fighters with the same eight pigments in another order.
    fn pigments() -> Vec<[u8; 8]> {
        vec![[0, 1, 2, 3, 4, 5, 6, 7], [1, 0, 3, 2, 5, 4, 7, 6]]
    }

    const KEYS: Source = Source::Keys(KeyboardSeat::Alone);
    const PAD: Source = Source::Pad(3);

    fn menu(item: Menu) -> MenuSet {
        let button = match item {
            Menu::Up => PadButton::DpadUp,
            Menu::Down => PadButton::DpadDown,
            Menu::Left => PadButton::DpadLeft,
            Menu::Right => PadButton::DpadRight,
            Menu::Confirm => PadButton::South,
            Menu::Cancel => PadButton::East,
            Menu::Previous => PadButton::LeftShoulder,
            Menu::Next => PadButton::RightShoulder,
            Menu::Start | Menu::Pause => PadButton::Start,
        };
        let mut pad = PadState::default();
        pad.set_button(button, true);
        pad.tick();
        MenuSet::from_pad(&pad, PadStyle::Xbox)
    }

    fn lobby() -> Lobby {
        Lobby::new(KEYS, pigments(), false)
    }

    #[test]
    fn one_player_can_start_against_a_cpu_with_two_presses() {
        let mut l = lobby();
        let fighter = l.slots[0].fighter;
        assert_eq!(l.press(KEYS, menu(Menu::Confirm)), Reply::Picked(fighter));
        assert!(l.everyone_ready());
        assert_eq!(l.press(KEYS, menu(Menu::Confirm)), Reply::Start);
        let players = l.players();
        assert_eq!(players.len(), 2);
        assert_eq!(players[0].1.seat, Seat::Human(KEYS));
    }

    #[test]
    fn a_second_pad_joins_a_closed_slot_and_must_be_ready_too() {
        let mut l = lobby();
        l.press(KEYS, menu(Menu::Confirm));
        assert_eq!(l.press(PAD, menu(Menu::Left)), Reply::Nothing);
        assert_eq!(l.press(PAD, menu(Menu::Confirm)), Reply::Confirmed);
        assert_eq!(l.slots[2].seat, Seat::Human(PAD));
        assert!(!l.everyone_ready());
        assert_eq!(l.press(KEYS, menu(Menu::Confirm)), Reply::Nothing);
        l.press(PAD, menu(Menu::Confirm));
        assert_eq!(l.press(KEYS, menu(Menu::Start)), Reply::Start);
        // Leaving again.
        l.press(PAD, menu(Menu::Cancel));
        assert!(!l.slots[2].ready);
        l.press(PAD, menu(Menu::Cancel));
        assert_eq!(l.slots[2].seat, Seat::Closed);
        assert_eq!(l.press(KEYS, menu(Menu::Cancel)), Reply::Undone);
        assert_eq!(l.press(KEYS, menu(Menu::Cancel)), Reply::Leave);
    }

    #[test]
    fn two_players_never_share_a_pigment() {
        let mut l = lobby();
        for pad in 0..2 {
            l.press(Source::Pad(pad), menu(Menu::Confirm));
        }
        // Everyone on the first fighter, each trying every colour.
        for slot in &mut l.slots {
            slot.seat = if slot.is_open() { slot.seat } else { Seat::Cpu(1) };
        }
        for _ in 0..40 {
            for hand in 0..l.hands.len() {
                l.hands[hand].row = Row::Fighter;
                l.change(hand, 1);
                l.hands[hand].row = Row::Colour;
                l.change(hand, if hand == 0 { 1 } else { -1 });
                for (i, a) in l.slots.iter().enumerate() {
                    for b in &l.slots[i + 1..] {
                        assert_ne!(l.pigment(a.fighter, a.palette), l.pigment(b.fighter, b.palette));
                    }
                }
            }
        }
    }

    #[test]
    fn four_players_never_share_a_pigment() {
        // Four fighters with the same pigments, each in another order.
        let table: Vec<[u8; 8]> = (0..4).map(|f| std::array::from_fn(|i| (i as u8 * 3 + f) % 8)).collect();
        let sources = [KEYS, PAD, Source::Pad(4), Source::Pad(5)];
        let buttons = [
            Menu::Up,
            Menu::Down,
            Menu::Left,
            Menu::Right,
            Menu::Left,
            Menu::Right,
            Menu::Confirm,
            Menu::Cancel,
            Menu::Previous,
            Menu::Next,
        ];
        let mut l = Lobby::new(KEYS, table, false);
        let mut random = 1_u32;
        let mut pick = |count: usize| {
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (random >> 16) as usize % count
        };
        let (mut full, mut mixed) = (0, 0);
        for _ in 0..50_000 {
            l.press(sources[pick(4)], menu(buttons[pick(buttons.len())]));
            let open = l.players();
            let mut colours: Vec<_> = open.iter().map(|(_, s)| l.pigment(s.fighter, s.palette)).collect();
            colours.sort_unstable();
            colours.dedup();
            assert_eq!(colours.len(), open.len(), "{open:?}");
            full += usize::from(open.len() == 4);
            mixed += usize::from((0..4).all(|f| open.iter().any(|(_, s)| s.fighter == f)));
        }
        assert!(full > 1000 && mixed > 100, "{full} {mixed}");
    }

    #[test]
    fn anyone_can_leave_while_the_first_player_does_nothing() {
        let mut l = lobby();
        assert_eq!(l.press(PAD, menu(Menu::Cancel)), Reply::Leave);
        l.press(KEYS, menu(Menu::Right));
        assert_eq!(l.press(PAD, menu(Menu::Cancel)), Reply::Nothing);
    }

    #[test]
    fn the_first_player_sets_up_the_cpus() {
        let mut l = lobby();
        l.press(KEYS, menu(Menu::Next));
        assert_eq!(l.hands[0].slot, 1);
        l.press(KEYS, menu(Menu::Up));
        l.press(KEYS, menu(Menu::Right));
        assert_eq!(l.slots[1].seat, Seat::Cpu(6));
        l.press(KEYS, menu(Menu::Next));
        assert_eq!((l.hands[0].slot, l.hands[0].row), (2, Row::Seat));
        l.press(KEYS, menu(Menu::Right));
        assert_eq!(l.slots[2].seat, Seat::Cpu(1));
        l.press(KEYS, menu(Menu::Left));
        assert_eq!(l.slots[2].seat, Seat::Closed);
        l.press(KEYS, menu(Menu::Cancel));
        assert_eq!(l.hands[0].slot, 0);
    }

    #[test]
    fn nobody_can_touch_another_players_slot() {
        let mut l = lobby();
        l.press(PAD, menu(Menu::Confirm));
        for _ in 0..8 {
            l.press(KEYS, menu(Menu::Next));
            assert_ne!(l.hands[0].slot, 2);
        }
    }

    #[test]
    fn two_players_share_a_keyboard() {
        let mut l = lobby();
        l.press(KEYS, menu(Menu::Up));
        l.press(KEYS, menu(Menu::Right));
        let left = Source::Keys(KeyboardSeat::Left);
        let right = Source::Keys(KeyboardSeat::Right);
        assert_eq!(l.slots[0].seat, Seat::Human(left));
        assert_eq!(l.press(KEYS, menu(Menu::Confirm)), Reply::Nothing);
        let mut keys = KeyState::default();
        keys.set(Key::K, true);
        keys.tick();
        let attack = MenuSet::from_player(&Bindings::keyboard(KeyboardSeat::Right), &PadState::default(), &keys);
        assert_eq!(l.press(right, attack), Reply::Confirmed);
        assert_eq!(l.slots[2].seat, Seat::Human(right));
        // Nobody can take the whole keyboard back while both halves are used.
        l.hands[0].row = Row::Seat;
        assert_eq!(l.press(left, menu(Menu::Left)), Reply::Nothing);
    }

    #[test]
    fn an_unplugged_pad_leaves_the_match() {
        let mut l = lobby();
        l.press(PAD, menu(Menu::Confirm));
        l.press(PAD, menu(Menu::Confirm));
        l.drop_missing(&Devices::new(input::Layout::Qwerty));
        assert_eq!(l.slots[2].seat, Seat::Closed);
        assert_eq!(l.hands.len(), 1);
    }

    #[test]
    fn training_keeps_one_player_and_one_dummy() {
        let mut l = Lobby::new(PAD, pigments(), true);
        assert_eq!(l.press(KEYS, menu(Menu::Confirm)), Reply::Nothing);
        l.press(PAD, menu(Menu::Next));
        l.press(PAD, menu(Menu::Up));
        for _ in 0..12 {
            l.press(PAD, menu(Menu::Right));
            assert!(l.slots[1].is_open());
        }
        l.press(PAD, menu(Menu::Next));
        assert_eq!(l.hands[0].slot, 0);
    }
}

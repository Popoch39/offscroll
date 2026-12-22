//! Final ranking of a match.

use sim::{MAX_FIGHTERS, MatchState, NONE};

/// Player numbers from first to last, with the rank of each. Equal players share a rank.
pub fn standings(state: &MatchState) -> Vec<(usize, usize)> {
    let key = |i: usize| (usize::from(state.winner) == i, state.fighters[i].ranking());
    let mut order: Vec<usize> = (0..state.players().min(MAX_FIGHTERS)).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(key(i)));
    let mut ranked: Vec<(usize, usize)> = Vec::with_capacity(order.len());
    for (place, &player) in order.iter().enumerate() {
        let rank = match ranked.last() {
            Some(&(last, rank)) if key(last) == key(player) => rank,
            _ => place + 1,
        };
        ranked.push((player, rank));
    }
    ranked
}

pub fn is_draw(state: &MatchState) -> bool {
    state.winner == NONE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(fighters: &[(u8, u32)], winner: u8) -> MatchState {
        let mut s = MatchState::default();
        s.rules.players = fighters.len() as u8;
        s.winner = winner;
        for (f, (stocks, out_at)) in s.fighters.iter_mut().zip(fighters) {
            f.stocks = *stocks;
            f.stats.out_at = *out_at;
        }
        s
    }

    #[test]
    fn last_one_standing_then_latest_fall() {
        let s = state(&[(0, 900), (2, 0), (0, 4000), (0, 100)], 1);
        assert_eq!(standings(&s), [(1, 1), (2, 2), (0, 3), (3, 4)]);
    }

    #[test]
    fn stocks_decide_at_time_up_and_the_winner_comes_first() {
        let s = state(&[(1, 0), (2, 0), (2, 0)], 2);
        assert_eq!(standings(&s), [(2, 1), (1, 2), (0, 3)]);
    }

    #[test]
    fn players_left_out_of_sudden_death_keep_the_order_of_their_stocks() {
        let mut s = state(&[(1, 0), (0, 500), (0, 500), (0, 300)], 0);
        for (f, stocks) in s.fighters.iter_mut().zip([3, 1, 2, 3]) {
            f.stats.stocks_before_sudden_death = stocks;
        }
        assert_eq!(standings(&s), [(0, 1), (3, 2), (2, 3), (1, 4)]);
    }

    #[test]
    fn a_double_fall_is_a_draw() {
        let s = state(&[(0, 500), (0, 500)], NONE);
        assert_eq!(standings(&s), [(0, 1), (1, 1)]);
        assert!(is_draw(&s));
    }
}

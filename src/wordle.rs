use crate::{
    config::{
        CROSSWORD_CENTER, CROSSWORD_SIZE, FRAGMENT_EXP, NUM_OF_LETTERS, TILE_EXP, WORD_LENGTH,
        WORDLE_LEVEL_EXP, WORDLE_LIST,
    },
    helpers::wordle_progress,
};
use bevy::prelude::*;

#[derive(Debug, Resource)]
pub struct CWGameState {
    pub player: Player,
    pub wordle: WordleGame,
    pub crossword: CrosswordGame,
}

impl CWGameState {
    pub fn new() -> Self {
        let player = Player {
            exp: 0,
            fragments: [0; NUM_OF_LETTERS],
            tiles: [0; NUM_OF_LETTERS],
        };

        let solution_vec: Vec<char> = WORDLE_LIST[0]
            .chars()
            .into_iter()
            .map(|c| c.to_ascii_uppercase())
            .collect();
        let solution = solution_vec.try_into().unwrap();
        let curr_level = WordleLevel {
            solution,
            guess_letter: Vec::new(),
            guess_progress: Vec::new(),
        };
        let wordle = WordleGame {
            curr_level,
            prev_levels: Vec::new(),
        };

        let mut crossword = CrosswordGame {
            fragment: [[None; CROSSWORD_SIZE]; CROSSWORD_SIZE],
            fragment_exp: [[0; CROSSWORD_SIZE]; CROSSWORD_SIZE],
            tile: [[None; CROSSWORD_SIZE]; CROSSWORD_SIZE],
            tile_exp: [[0; CROSSWORD_SIZE]; CROSSWORD_SIZE],
        };

        for (yi, row) in crossword.fragment_exp.iter_mut().enumerate() {
            for (xi, fragment_exp) in row.iter_mut().enumerate() {
                let row_mul = i32::abs(yi as i32 - CROSSWORD_CENTER);
                let col_mul = i32::abs(xi as i32 - CROSSWORD_CENTER);
                let exp_mul = (row_mul + col_mul) as u32;
                *fragment_exp = FRAGMENT_EXP * exp_mul;
            }
        }

        for (yi, row) in crossword.tile_exp.iter_mut().enumerate() {
            for (xi, tile_exp) in row.iter_mut().enumerate() {
                let row_mul = i32::abs(yi as i32 - CROSSWORD_CENTER);
                let col_mul = i32::abs(xi as i32 - CROSSWORD_CENTER);
                let exp_mul = (row_mul + col_mul) as u32;
                *tile_exp = TILE_EXP * exp_mul;
            }
        }

        Self {
            player,
            wordle,
            crossword,
        }
    }

    pub fn wordle_submit_guess(&mut self, guess: [char; WORD_LENGTH]) {
        assert!(guess.iter().all(|c| c.is_ascii_uppercase()));

        let progress = wordle_progress(self.wordle.curr_level.solution, guess);
        self.wordle.curr_level.guess_letter.push(guess);
        self.wordle.curr_level.guess_progress.push(progress);
    }

    pub fn next_level(&mut self) {
        let Some(progress) = self.wordle.curr_level.guess_progress.last() else {
            return;
        };

        if progress.iter().all(|p| matches!(p, Progress::Correct)) {
            self.player.exp += WORDLE_LEVEL_EXP;
            self.wordle.prev_levels.push(self.wordle.curr_level.clone());
            self.wordle.curr_level = self.new_wordle_level();
        }
    }

    pub fn crossword_insert_fragment(&mut self, f_idx: usize, x: usize, y: usize) {
        assert!(f_idx < NUM_OF_LETTERS);
        assert!(x < CROSSWORD_SIZE);
        assert!(y < CROSSWORD_SIZE);

        let player_has_fragment = self.player.fragments[f_idx] > 0;
        let fragment_dne_at_xy = self.crossword.fragment[y][x].is_none();
        let can_place_frag = match (x, y) {
            (0, 0) => true,
            (0, _) => self.crossword.fragment[y - 1][x].is_some(),
            (_, 0) => self.crossword.fragment[y][x - 1].is_some(),
            _ => {
                let frag_dse_across = self.crossword.fragment[y][x - 1].is_some();
                let frag_dse_down = self.crossword.fragment[y - 1][x].is_some();
                frag_dse_across || frag_dse_down
            }
        };

        if player_has_fragment && fragment_dne_at_xy && can_place_frag {
            let letter = (f_idx as u8 + 'A' as u8) as char;
            self.player.fragments[f_idx] -= 1;
            self.crossword.fragment[y][x] = Some(letter);
            self.player.exp += self.crossword.fragment_exp[y][x];
            self.crossword.fragment_exp[y][x] = 0;
        }
    }

    pub fn crossword_insert_tile(&mut self, t_idx: usize, x: usize, y: usize) {
        assert!(t_idx < NUM_OF_LETTERS);
        assert!(x < CROSSWORD_SIZE);
        assert!(y < CROSSWORD_SIZE);

        let player_has_tile = self.player.tiles[t_idx] > 0;
        let frag_dse_at_xy = self.crossword.fragment[y][x].is_some();
        let tile_dne_at_xy = self.crossword.tile[y][x].is_none();

        if player_has_tile && frag_dse_at_xy && tile_dne_at_xy {
            let letter = (t_idx as u8 + 'A' as u8) as char;

            self.player.tiles[t_idx] -= 1;
            self.crossword.tile[y][x] = Some(letter);

            self.player.exp += self.crossword.tile_exp[y][x];
            self.crossword.tile_exp[y][x] = 0;
        }
    }

    fn new_wordle_level(&self) -> WordleLevel {
        let level_id = self.wordle.prev_levels.len();
        let solution_vec: Vec<char> = WORDLE_LIST[level_id % WORDLE_LIST.len()]
            .chars()
            .into_iter()
            .map(|c| c.to_ascii_uppercase())
            .collect();

        let solution = solution_vec.try_into().unwrap();
        WordleLevel {
            solution,
            guess_letter: Vec::new(),
            guess_progress: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct Player {
    pub exp: u32,
    pub fragments: [u32; NUM_OF_LETTERS],
    pub tiles: [u32; NUM_OF_LETTERS],
}

#[derive(Clone, Debug)]
pub struct WordleGame {
    pub curr_level: WordleLevel,
    pub prev_levels: Vec<WordleLevel>,
}

#[derive(Clone, Debug)]
pub struct WordleLevel {
    pub solution: [char; WORD_LENGTH],
    pub guess_letter: Vec<[char; WORD_LENGTH]>,
    pub guess_progress: Vec<[Progress; WORD_LENGTH]>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Progress {
    Absent,
    Present,
    Correct,
}

#[derive(Debug)]
pub struct CrosswordGame {
    pub fragment: [[Option<char>; CROSSWORD_SIZE]; CROSSWORD_SIZE],
    pub fragment_exp: [[u32; CROSSWORD_SIZE]; CROSSWORD_SIZE],
    pub tile: [[Option<char>; CROSSWORD_SIZE]; CROSSWORD_SIZE],
    pub tile_exp: [[u32; CROSSWORD_SIZE]; CROSSWORD_SIZE],
}

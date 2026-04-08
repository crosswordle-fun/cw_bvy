pub struct CWGameState {
    pub player: Player,
    pub wordle: WordleGame,
    pub crossword: CrosswordGame,
}

pub struct Player {
    pub exp: u32,
    pub fragments: [u32; 26],
    pub tiles: [u32; 26],
}

pub struct WordleGame {
    pub curr_level: WordleLevel,
    pub prev_levels: Vec<WordleLevel>,
}

pub struct WordleLevel {
    pub solution: [char; 5],
    pub guess_letter: Vec<[char; 5]>,
    pub guess_progress: Vec<[Progress; 5]>,
}

pub enum Progress {
    Absent,
    Present,
    Correct,
}

pub struct CrosswordGame {
    pub fragments: [[Option<char>; 100]; 100],
    pub tiles: [[Option<char>; 100]; 100],
    pub exp_rewards: [[u32; 100]; 100],
}

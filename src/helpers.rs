use crate::{config::WORD_LENGTH, wordle::Progress};

pub fn wordle_progress(
    solution: [char; WORD_LENGTH],
    guess: [char; WORD_LENGTH],
) -> [Progress; WORD_LENGTH] {
    let mut hints = [Progress::Absent; WORD_LENGTH];
    let mut unmatched_solution = [None; WORD_LENGTH];

    for i in 0..WORD_LENGTH {
        if solution[i] == guess[i] {
            hints[i] = Progress::Correct;
        } else {
            unmatched_solution[i] = Some(solution[i]);
        }
    }

    for i in 0..WORD_LENGTH {
        if hints[i] == Progress::Correct {
            continue;
        }

        if let Some(match_index) = unmatched_solution
            .iter()
            .position(|candidate| *candidate == Some(guess[i]))
        {
            hints[i] = Progress::Present;
            unmatched_solution[match_index] = None;
        }
    }

    hints
}

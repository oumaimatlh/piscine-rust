
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NotEnoughPinsLeft,
    GameComplete,
}

pub struct BowlingGame {
    rolls: Vec<u32>,
}

impl BowlingGame {
    pub fn new() -> Self {
        Self {
            rolls: Vec::new(),
        }
    }

    // Returns the current frame and its starting roll index.
    fn frame_position(&self) -> (usize, usize) {
        let mut index = 0;

        for frame in 1..10 {
            if index >= self.rolls.len() {
                return (frame, index);
            }

            if self.rolls[index] == 10 {
                index += 1;
            } else {
                if index + 1 >= self.rolls.len() {
                    return (frame, index);
                }

                index += 2;
            }
        }

        (10, index)
    }

   
fn is_complete(&self) -> bool {
    let (_, index) = self.frame_position();

    if index >= self.rolls.len() {
        return false;
    }

    let last = &self.rolls[index..];

    if last.len() < 2 {
        return false;
    }

    if last[0] == 10 {
        last.len() >= 3
    } else if last[0] + last[1] == 10 {
        last.len() >= 3
    } else {
        last.len() >= 2
    }
}

pub fn roll(&mut self, pins: u32) -> Result<(), Error> {
    if self.is_complete() {
        return Err(Error::GameComplete);
    }

    let (frame, index) = self.frame_position();

    let pins_left = if frame < 10 {
        if index < self.rolls.len() {
            10 - self.rolls[index]
        } else {
            10
        }
    } else {
        let last = &self.rolls[index..];

        match last.len() {
            0 => 10,
            1 => {
                if last[0] == 10 {
                    10
                } else {
                    10 - last[0]
                }
            }
            2 => {
                if last[0] == 10 {
                    10
                } else if last[0] + last[1] == 10 {
                    10
                } else {
                    return Err(Error::GameComplete);
                }
            }
            _ => return Err(Error::GameComplete),
        }
    };

    if pins > pins_left {
        return Err(Error::NotEnoughPinsLeft);
    }

    self.rolls.push(pins);

    Ok(())
}

    pub fn score(&self) -> Option<u32> {
        if !self.is_complete() {
            return None;
        }

        let mut score = 0;
        let mut index = 0;

        // Calculate the first 9 frames.
        for _ in 0..9 {
            if self.rolls[index] == 10 {
                // Strike
                score += 10
                    + self.rolls[index + 1]
                    + self.rolls[index + 2];

                index += 1;
            } else if self.rolls[index] + self.rolls[index + 1] == 10 {
                // Spare
                score += 10 + self.rolls[index + 2];

                index += 2;
            } else {
                // Normal frame
                score += self.rolls[index]
                    + self.rolls[index + 1];

                index += 2;
            }
        }

        for roll in &self.rolls[index..] {
            score += roll;
        }

        Some(score)
    }
}

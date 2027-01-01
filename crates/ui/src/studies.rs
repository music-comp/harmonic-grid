//! Local fixtures for the native mock-up. No transport, MIDI or engine state.
pub const NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Study {
    Recipe,
    Neighbours,
    Rhythm,
    Palette,
    #[default]
    Walk,
}

impl Study {
    pub const ALL: [Self; 5] = [
        Self::Recipe,
        Self::Neighbours,
        Self::Rhythm,
        Self::Palette,
        Self::Walk,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Recipe => "Voice recipe",
            Self::Neighbours => "Neighbours",
            Self::Rhythm => "Rhythm",
            Self::Palette => "Palette",
            Self::Walk => "Walk",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Recipe {
    Chain,
    #[default]
    Fifths,
    Thirds,
}

impl Recipe {
    pub fn edges(self) -> &'static [(usize, usize, &'static str)] {
        match self {
            Self::Chain => &[(0, 1, "M3"), (1, 2, "m3"), (2, 3, "M3")],
            Self::Fifths => &[(0, 2, "P5"), (1, 3, "P5")],
            Self::Thirds => &[(0, 1, "M3"), (2, 3, "M3")],
        }
    }

    // Follow only the arrows downstream of voice zero. Independent roots stay put.
    pub fn notes(self, sharp: bool) -> [Note; 4] {
        let mut raised = [sharp, false, false, false];
        for &(from, to, _) in self.edges() {
            raised[to] = raised[from];
        }
        std::array::from_fn(|i| {
            let key = [0, 4, 7, 11][i];
            Note {
                class: (key + usize::from(raised[i])) % 12,
                name: format!("{}{}4", NAMES[key], if raised[i] { "#" } else { "" }),
            }
        })
    }
}

pub struct Note {
    pub class: usize,
    pub name: String,
}

pub const DM7: [usize; 4] = [2, 5, 9, 0];

#[derive(Default)]
pub struct Neighbours {
    pub diatonic: bool,
    pub movement: Option<(usize, i32)>,
}

impl Neighbours {
    pub fn allowed(&self, movement: (usize, i32)) -> bool {
        // Of these eight single-voice moves, only C -> B gives a diatonic seventh (Bm7b5).
        !self.diatonic || movement == (3, -1)
    }

    pub fn set_diatonic(&mut self, enabled: bool) {
        self.diatonic = enabled;
        self.movement = self.movement.filter(|&m| self.allowed(m));
    }

    pub fn notes(&self) -> [Note; 4] {
        std::array::from_fn(|i| {
            let class = match self.movement {
                Some((voice, delta)) if voice == i => transpose(DM7[i], delta),
                _ => DM7[i],
            };
            Note {
                class,
                name: NAMES[class].to_owned(),
            }
        })
    }
}

pub fn transpose(class: usize, delta: i32) -> usize {
    (class as i32 + delta).rem_euclid(12) as usize
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rhythm {
    pub pulses: usize,
    pub steps: usize,
    pub rotation: usize,
}

impl Default for Rhythm {
    fn default() -> Self {
        Self {
            pulses: 5,
            steps: 16,
            rotation: 0,
        }
    }
}

impl Rhythm {
    pub fn adjusted(mut self, row: usize, delta: i32) -> Self {
        match row {
            0 => self.pulses = (self.pulses as i32 + delta).clamp(1, self.steps as i32) as usize,
            1 => self.steps = (self.steps as i32 + delta).clamp(4, 20) as usize,
            _ => {
                self.rotation =
                    (self.rotation as i32 + delta).rem_euclid(self.steps as i32) as usize
            }
        }
        self.pulses = self.pulses.min(self.steps);
        self.rotation %= self.steps;
        self
    }

    pub fn hits(self) -> Vec<usize> {
        (0..self.steps)
            .filter(|&i| {
                harmonic_grid_engine::euclidean_hit(
                    i as u64,
                    self.pulses,
                    self.steps,
                    self.rotation,
                )
            })
            .collect()
    }

    pub fn summary(self, hits: &[usize]) -> String {
        if self.pulses > 8 {
            return format!("{} pulses", self.pulses);
        }
        hits.iter()
            .enumerate()
            .map(|(i, hit)| {
                let next = hits.get(i + 1).copied().unwrap_or(hits[0] + self.steps);
                (next - hit).to_string()
            })
            .collect::<Vec<_>>()
            .join(" · ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_rhythms_balance_gaps_and_wrap_rotation() {
        for steps in 4..=20 {
            for pulses in 1..=steps {
                for rotation in 0..steps {
                    let r = Rhythm {
                        pulses,
                        steps,
                        rotation,
                    };
                    let hits = r.hits();
                    assert_eq!(hits.len(), pulses);
                    assert!(hits.contains(&rotation));
                    for (i, hit) in hits.iter().enumerate() {
                        let next = hits.get(i + 1).copied().unwrap_or(hits[0] + steps);
                        assert!((steps / pulses..=steps.div_ceil(pulses)).contains(&(next - hit)));
                    }
                    let shorter = r.adjusted(1, -1);
                    assert!(shorter.pulses <= shorter.steps && shorter.rotation < shorter.steps);
                    assert_eq!(r.adjusted(2, -1).adjusted(2, 1), r);
                }
            }
        }
    }
}

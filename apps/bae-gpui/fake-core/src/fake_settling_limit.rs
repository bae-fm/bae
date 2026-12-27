//! When a settle wait gives up.

use std::time::{Duration, Instant};

use crate::OwedAnswers;

/// When a settle wait gives up: once the app takes longer than `duration` over one answer, or the
/// wait has handed on more than `most_answers`. Each answer that the line hands on gives the app
/// the whole duration again, so the time that a chain of answers takes together does not run the
/// wait out. The count ends the wait of an app that asks for answers without end. The caller
/// reads the clock.
pub struct FakeSettlingLimit {
    duration: Duration,
    line: OwedAnswers,
    most_answers: usize,
    began: Instant,
    answers_before: usize,
    handed_on: usize,
    end: Instant,
}

impl FakeSettlingLimit {
    pub fn new(
        duration: Duration,
        line: &OwedAnswers,
        most_answers: usize,
        began: Instant,
    ) -> Self {
        let answers_before = line.answers_handed_on();
        Self {
            duration,
            line: line.clone(),
            most_answers,
            began,
            answers_before,
            handed_on: answers_before,
            end: began + duration,
        }
    }

    /// The end of the wait, which this reads at `now`: `duration` after the reading that first
    /// saw the last answer handed on. Once the wait has handed on more than `most_answers`, the
    /// end is the wait's start, so that it runs out at this check, as at a deadline.
    pub fn current(&mut self, now: Instant) -> Instant {
        if self.asked_without_end() {
            return self.began;
        }
        let handed_on = self.line.answers_handed_on();
        if handed_on != self.handed_on {
            self.handed_on = handed_on;
            self.end = now + self.duration;
        }
        self.end
    }

    /// What the failure of a wait that ran out says the app was doing: `busy`, and, once the wait
    /// handed on more answers than it takes, that too, with the last calls and reads answered,
    /// which show what the app keeps asking for.
    pub fn at_the_end(&self, busy: String) -> String {
        if !self.asked_without_end() {
            return busy;
        }
        let last: Vec<_> = self.line.last_answered().iter().map(ToString::to_string).collect();
        format!(
            "{busy}; the wait had handed on more than {} answers, more than a wait takes, the last of them to {}",
            self.most_answers,
            last.join(", ")
        )
    }

    fn asked_without_end(&self) -> bool {
        self.line.answers_handed_on() - self.answers_before > self.most_answers
    }
}

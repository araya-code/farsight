//! Exercise catalog and timed instructions.
use crate::model::*;

struct Card {
    id: &'static str,
    title: &'static str,
    evidence: &'static str,
    caveat: &'static str,
    steps: &'static [&'static str],
    duration: u32,
}

const GAZE: Card = Card {
    id: "gaze",
    title: "Distance gaze",
    evidence: "limited",
    caveat: "Turn a light on if the room is dark. Use the farthest visible point if you cannot see 6 m away.",
    steps: &[
        "Look through a window or across the room at something at least 6 m (20 ft) away.",
        "Let your eyes rest without trying to make the view sharper.",
        "Blink normally.",
    ],
    duration: 20,
};

pub(crate) const BLINK_DURATION: u32 = 120;
const BLINK: Card = Card {
    id: "blink",
    title: "Full-blink set",
    evidence: "limited",
    caveat: "Sit comfortably with your face relaxed. Repeat 15 cycles, up to three sets daily. Avoid hard squeezing. Skip after eye or eyelid surgery.",
    steps: &["Close your eyes gently", "Open your eyes", "Close and squeeze your lids comfortably", "Open and relax"],
    duration: BLINK_DURATION,
};

const CARDS: [Card; 8] = [
    GAZE,
    BLINK,
    Card {
        id: "nearFar", title: "Near-far focus shift", evidence: "limited",
        caveat: "Ask your eye examiner first. Repeat 10 rounds, up to twice a day.",
        steps: &["Look at your thumb or a pen 30–40 cm away for five seconds.", "Look at something at least 6 m (20 ft) away for five seconds."],
        duration: 100,
    },
    Card {
        id: "palms", title: "Closed-eye rest", evidence: "none",
        caveat: "Use clean hands and avoid any pressure on your eyes.",
        steps: &["Rub your hands to warm them.", "Cup them over your closed eyes, keeping your hands clear of your eyes.", "Breathe slowly, then open your eyes gently."],
        duration: 30,
    },
    Card {
        id: "circles", title: "Slow eye rolling", evidence: "none",
        caveat: "Stop if you feel dizzy.",
        steps: &["Keep your head still. Look up, right, down and left in a slow circle. Repeat three times.", "Reverse direction for three slow circles."],
        duration: 30,
    },
    Card {
        id: "eight", title: "Figure-8 tracing", evidence: "none",
        caveat: "Stop if you feel dizzy or see double.",
        steps: &["Picture a large sideways eight about 3 m away. Trace it slowly while keeping your head still.", "Reverse direction."],
        duration: 60,
    },
    Card {
        id: "compress", title: "Warm compress", evidence: "care",
        caveat: "Use comfortably warm water and avoid pressure. Skip if you have a painful red eye.",
        steps: &["Wet a clean cloth with comfortably warm water and test it on your wrist.", "Remove contact lenses. Hold the cloth on closed lids and rewarm it as needed."],
        duration: 300,
    },
    Card {
        id: "pencil", title: "Pencil push-ups", evidence: "clinician",
        caveat: "Follow your clinician’s instructions for convergence insufficiency. This may increase strain if the cause is different.",
        steps: &["Hold a pencil at arm’s length and look at the tip.", "Bring it slowly toward your nose while keeping the tip single.", "Stop when it doubles, then move it back out."],
        duration: 0,
    },
];

fn card(id: &str) -> Option<&'static Card> {
    CARDS.iter().find(|card| card.id == id)
}

pub(crate) fn known(id: &str) -> bool {
    card(id).is_some()
}

pub(crate) fn duration(id: &str) -> Option<u32> {
    card(id)
        .map(|card| card.duration)
        .filter(|&duration| duration > 0)
}

/// Full catalog in display order.
pub fn catalog() -> Vec<Exercise> {
    CARDS
        .iter()
        .map(|card| Exercise {
            id: card.id.into(),
            title: card.title.into(),
            evidence: card.evidence.into(),
            caveat: card.caveat.into(),
            steps: card.steps.iter().map(|step| (*step).into()).collect(),
            duration_sec: card.duration,
            locked: card.id == "pencil",
        })
        .collect()
}

/// Guidance for a running session at elapsed_sec.
pub fn guidance(
    kind: Kind,
    exercise_id: Option<&str>,
    elapsed_sec: u32,
    settings: &Settings,
) -> (u16, u16, String, String) {
    if let Some(card) = exercise_id.and_then(card) {
        let elapsed = elapsed_sec.min(card.duration.saturating_sub(1));
        let (step, cycle, detail) = match card.id {
            "blink" => (
                (elapsed % 8 / 2) as u16,
                (elapsed / 8 + 1) as u16,
                "Hold for two seconds.",
            ),
            "nearFar" => ((elapsed / 5 % 2) as u16, 0, card.caveat),
            "compress" => (1, 0, card.caveat),
            _ => (
                (elapsed as usize * card.steps.len() / card.duration.max(1) as usize) as u16,
                0,
                card.caveat,
            ),
        };
        if card.id == "pencil" && !settings.pencil_acknowledged {
            return (0, 0, card.title.into(), "Ask your eye doctor first.".into());
        }
        return (
            step,
            cycle,
            card.steps[usize::from(step)].into(),
            detail.into(),
        );
    }
    let (step, instruction, detail) = match kind {
        Kind::Micro | Kind::Practice => (
            0,
            "Look into the distance",
            "Find something 6 m (20 ft) away. Blink gently five times.",
        ),
        Kind::Long | Kind::Extended if elapsed_sec < 60 => (
            0,
            "Step away from the screen",
            "Stand, relax your shoulders and look far away.",
        ),
        Kind::Long => (
            1,
            "Step away from the screen",
            "Move around. Drink if thirsty.",
        ),
        Kind::Extended => (
            1,
            "Take a walk outside if you can.",
            "Move around. Drink if thirsty.",
        ),
        Kind::Exercise => (0, "Take a moment to rest", "Stop if uncomfortable."),
    };
    (step, 0, instruction.into(), detail.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults;

    fn settings() -> Settings {
        defaults(Profile::Prevent, "2026-12-23")
    }

    #[test]
    fn catalog_has_stable_ids_and_durations() {
        let cards = catalog();
        assert_eq!(
            cards
                .iter()
                .map(|card| card.id.as_str())
                .collect::<Vec<_>>(),
            ["gaze", "blink", "nearFar", "palms", "circles", "eight", "compress", "pencil"]
        );
        assert_eq!(
            cards
                .iter()
                .map(|card| card.duration_sec)
                .collect::<Vec<_>>(),
            [20, 120, 100, 30, 30, 60, 300, 0]
        );
        assert!(cards[7].locked && duration("pencil").is_none());
    }

    #[test]
    fn blink_alternates_every_two_seconds_for_fifteen_cycles() {
        for (time, step, cycle) in [
            (0, 0, 1),
            (2, 1, 1),
            (4, 2, 1),
            (6, 3, 1),
            (8, 0, 2),
            (119, 3, 15),
            (120, 3, 15),
        ] {
            let (index, cycle_number, _, _) =
                guidance(Kind::Long, Some("blink"), time, &settings());
            assert_eq!((index, cycle_number), (step, cycle));
        }
    }

    #[test]
    fn near_far_switches_targets_every_five_seconds() {
        let step = |time| guidance(Kind::Exercise, Some("nearFar"), time, &settings()).0;
        assert_eq!([step(4), step(5), step(10), step(99)], [0, 1, 0, 1]);
    }

    #[test]
    fn long_guidance_changes_after_one_minute() {
        let s = settings();
        assert_eq!(guidance(Kind::Long, None, 59, &s).0, 0);
        assert_eq!(
            guidance(Kind::Long, None, 60, &s).3,
            "Move around. Drink if thirsty."
        );
        assert_eq!(
            guidance(Kind::Extended, None, 60, &s).2,
            "Take a walk outside if you can."
        );
    }
}

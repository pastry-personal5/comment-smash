//! The Premier League clubs of the 2026/27 season. Update the list each season.

#[derive(Debug, PartialEq, Eq)]
pub struct Club {
    /// Our own ID, which stays the same if the name or a web source changes.
    pub id: &'static str,
    pub name: &'static str,
}

const fn club(id: &'static str, name: &'static str) -> Club {
    Club { id, name }
}

/// In alphabetical order.
pub static CLUBS: [Club; 20] = [
    club("arsenal", "Arsenal"),
    club("aston-villa", "Aston Villa"),
    club("bournemouth", "Bournemouth"),
    club("brentford", "Brentford"),
    club("brighton", "Brighton"),
    club("chelsea", "Chelsea"),
    club("coventry-city", "Coventry City"),
    club("crystal-palace", "Crystal Palace"),
    club("everton", "Everton"),
    club("fulham", "Fulham"),
    club("hull-city", "Hull City"),
    club("ipswich-town", "Ipswich Town"),
    club("leeds-united", "Leeds United"),
    club("liverpool", "Liverpool"),
    club("manchester-city", "Manchester City"),
    club("manchester-united", "Manchester United"),
    club("newcastle-united", "Newcastle United"),
    club("nottingham-forest", "Nottingham Forest"),
    club("sunderland", "Sunderland"),
    club("tottenham-hotspur", "Tottenham Hotspur"),
];

pub fn by_id(id: &str) -> Option<&'static Club> {
    CLUBS.iter().find(|club| club.id == id)
}

/// One side of a match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Side {
    Club(&'static Club),
    /// The name of a club outside the Premier League, as its source gives it.
    Other(String),
}

impl Side {
    pub fn name(&self) -> &str {
        match self {
            Self::Club(club) => club.name,
            Self::Other(name) => name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clubs_are_sorted_and_have_their_own_ids() {
        assert!(CLUBS.is_sorted_by(|a, b| a.name < b.name));
        for club in &CLUBS {
            assert_eq!(by_id(club.id), Some(club));
        }
        assert_eq!(by_id("wrexham"), None);
    }
}

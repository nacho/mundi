use crate::region_names::{N_, NC_};
use gettextrs::{gettext, pgettext};
use std::sync::OnceLock;

#[derive(Clone)]
pub struct Country {
    pub id: &'static str,
    name_msgid: &'static str,
    pub exercises: &'static [MapExercise],
}

impl Country {
    pub fn name(&self) -> String {
        gettext(self.name_msgid)
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ExerciseKind {
    #[default]
    Standard,
    Capitals,
}

#[derive(Clone)]
pub struct MapExercise {
    pub id: &'static str,
    pub country_id: &'static str,
    title_msgid: &'static str,
    // Optional gettext message context, used to disambiguate identical
    // English titles that translate differently (e.g. "States" is
    // "Bundesländer" for Germany but "Bundesstaaten" for the US/India).
    title_context: Option<&'static str>,
    pub svg_resource: &'static str,
    pub regions: &'static [(&'static str, &'static str)],
    pub group: Option<&'static str>,
    pub kind: ExerciseKind,
    pub alternates: &'static [(&'static str, &'static str)],
}

impl MapExercise {
    pub fn title(&self) -> String {
        match self.title_context {
            Some(context) => pgettext(context, self.title_msgid),
            None => gettext(self.title_msgid),
        }
    }

    pub fn stats_path(&self) -> String {
        format!(
            "/io/github/nacho/mundi/stats/{}/{}/",
            self.country_id, self.id
        )
    }
}

static SPAIN_EXERCISES: &[MapExercise] = &[
    MapExercise {
        id: "communities",
        country_id: "spain",
        title_msgid: N_("Autonomous Communities"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/communities.svg",
        regions: crate::region_names::SPAIN_COMMUNITIES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "community-capitals",
        country_id: "spain",
        title_msgid: N_("Capitals of Autonomous Communities"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/community-capitals.svg",
        regions: crate::region_names::SPAIN_COMMUNITY_CAPITALS,
        group: None,
        kind: ExerciseKind::Capitals,
        alternates: &[("Las Palmas", "Santa Cruz de Tenerife")],
    },
    MapExercise {
        id: "provinces",
        country_id: "spain",
        title_msgid: N_("Provinces"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/provinces.svg",
        regions: crate::region_names::SPAIN_PROVINCES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "rivers",
        country_id: "spain",
        title_msgid: N_("Rivers"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/rivers.svg",
        regions: crate::region_names::SPAIN_RIVERS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "lakes",
        country_id: "spain",
        title_msgid: N_("Lakes"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/lakes.svg",
        regions: crate::region_names::SPAIN_LAKES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "mountain-ranges",
        country_id: "spain",
        title_msgid: N_("Mountain Ranges"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/mountains.svg",
        regions: crate::region_names::SPAIN_MOUNTAIN_RANGES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "peaks",
        country_id: "spain",
        title_msgid: N_("Peaks and Volcanoes"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/peaks.svg",
        regions: crate::region_names::SPAIN_PEAKS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "seas",
        country_id: "spain",
        title_msgid: N_("Seas"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/seas.svg",
        regions: crate::region_names::SPAIN_SEAS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "islands",
        country_id: "spain",
        title_msgid: N_("Islands and Archipelagos"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/islands.svg",
        regions: crate::region_names::SPAIN_ISLANDS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "plains-hills",
        country_id: "spain",
        title_msgid: N_("Plains and Hills"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/plains-hills.svg",
        regions: crate::region_names::SPAIN_PLAINS_HILLS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "gulfs-peninsulas",
        country_id: "spain",
        title_msgid: N_("Gulfs and Peninsulas"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/spain/gulfs-peninsulas.svg",
        regions: crate::region_names::SPAIN_GULFS_PENINSULAS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "galicia-provinces",
        country_id: "spain",
        title_msgid: N_("Provinces"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/galicia/provinces.svg",
        regions: crate::region_names::GALICIA_PROVINCES,
        group: Some(N_("Galicia")),
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "galicia-islands",
        country_id: "spain",
        title_msgid: N_("Islands"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/galicia/islands.svg",
        regions: crate::region_names::GALICIA_ISLANDS,
        group: Some(N_("Galicia")),
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
];

static FRANCE_EXERCISES: &[MapExercise] = &[MapExercise {
    id: "regions",
    country_id: "france",
    title_msgid: N_("Regions"),
    title_context: None,
    svg_resource: "/io/github/nacho/mundi/maps/france/regions.svg",
    regions: crate::region_names::FRANCE_REGIONS,
    group: None,
    kind: ExerciseKind::Standard,
    alternates: &[],
}];

static GERMANY_EXERCISES: &[MapExercise] = &[
    MapExercise {
        id: "states",
        country_id: "germany",
        title_msgid: NC_("Germany", "States"),
        title_context: Some("Germany"),
        svg_resource: "/io/github/nacho/mundi/maps/germany/states.svg",
        regions: crate::region_names::GERMANY_STATES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "state-capitals",
        country_id: "germany",
        title_msgid: N_("State Capitals"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/germany/state-capitals.svg",
        regions: crate::region_names::GERMANY_STATE_CAPITALS,
        group: None,
        kind: ExerciseKind::Capitals,
        alternates: &[],
    },
];

static SWITZERLAND_EXERCISES: &[MapExercise] = &[MapExercise {
    id: "cantons",
    country_id: "switzerland",
    title_msgid: N_("Cantons"),
    title_context: None,
    svg_resource: "/io/github/nacho/mundi/maps/switzerland/cantons.svg",
    regions: crate::region_names::SWITZERLAND_CANTONS,
    group: None,
    kind: ExerciseKind::Standard,
    alternates: &[],
}];

static ITALY_EXERCISES: &[MapExercise] = &[
    MapExercise {
        id: "regions",
        country_id: "italy",
        title_msgid: N_("Regions"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/italy/regions.svg",
        regions: crate::region_names::ITALY_REGIONS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "region-capitals",
        country_id: "italy",
        title_msgid: N_("Capitals of Regions"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/italy/region-capitals.svg",
        regions: crate::region_names::ITALY_REGION_CAPITALS,
        group: None,
        kind: ExerciseKind::Capitals,
        alternates: &[],
    },
    MapExercise {
        id: "rivers",
        country_id: "italy",
        title_msgid: N_("Rivers"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/italy/rivers.svg",
        regions: crate::region_names::ITALY_RIVERS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "lakes",
        country_id: "italy",
        title_msgid: N_("Lakes"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/italy/lakes.svg",
        regions: crate::region_names::ITALY_LAKES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "mountain-ranges",
        country_id: "italy",
        title_msgid: N_("Mountain Ranges"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/italy/mountains.svg",
        regions: crate::region_names::ITALY_MOUNTAIN_RANGES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "peaks",
        country_id: "italy",
        title_msgid: N_("Peaks and Volcanoes"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/italy/peaks.svg",
        regions: crate::region_names::ITALY_PEAKS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "seas",
        country_id: "italy",
        title_msgid: N_("Seas"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/italy/seas.svg",
        regions: crate::region_names::ITALY_SEAS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "islands",
        country_id: "italy",
        title_msgid: N_("Islands and Archipelagos"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/italy/islands.svg",
        regions: crate::region_names::ITALY_ISLANDS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "plains-hills",
        country_id: "italy",
        title_msgid: N_("Plains and Hills"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/italy/plains-hills.svg",
        regions: crate::region_names::ITALY_PLAINS_HILLS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "gulfs-peninsulas",
        country_id: "italy",
        title_msgid: N_("Gulfs and Peninsulas"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/italy/gulfs-peninsulas.svg",
        regions: crate::region_names::ITALY_GULFS_PENINSULAS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
];

static INDIA_EXERCISES: &[MapExercise] = &[MapExercise {
    id: "states",
    country_id: "india",
    title_msgid: NC_("India", "States"),
    title_context: Some("India"),
    svg_resource: "/io/github/nacho/mundi/maps/india/states.svg",
    regions: crate::region_names::INDIA_STATES,
    group: None,
    kind: ExerciseKind::Standard,
    alternates: &[],
}];

static JAPAN_EXERCISES: &[MapExercise] = &[MapExercise {
    id: "prefectures",
    country_id: "japan",
    title_msgid: N_("Prefectures"),
    title_context: None,
    svg_resource: "/io/github/nacho/mundi/maps/japan/prefectures.svg",
    regions: crate::region_names::JAPAN_PREFECTURES,
    group: None,
    kind: ExerciseKind::Standard,
    alternates: &[],
}];

static WORLD_EXERCISES: &[MapExercise] = &[
    MapExercise {
        id: "continents",
        country_id: "world",
        title_msgid: N_("Continents"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/world/continents.svg",
        regions: crate::region_names::WORLD_CONTINENTS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "africa-countries",
        country_id: "world",
        title_msgid: N_("Countries of Africa"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/africa/countries.svg",
        regions: crate::region_names::AFRICA_COUNTRIES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "america-countries",
        country_id: "world",
        title_msgid: N_("Countries of America"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/america/countries.svg",
        regions: crate::region_names::AMERICA_COUNTRIES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "asia-countries",
        country_id: "world",
        title_msgid: N_("Countries of Asia"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/asia/countries.svg",
        regions: crate::region_names::ASIA_COUNTRIES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "europe-countries",
        country_id: "world",
        title_msgid: N_("Countries of Europe"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/europe/countries.svg",
        regions: crate::region_names::EUROPE_COUNTRIES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "europe-capitals",
        country_id: "world",
        title_msgid: N_("Capitals of Europe"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/europe/capitals.svg",
        regions: crate::region_names::EUROPE_CAPITALS,
        group: None,
        kind: ExerciseKind::Capitals,
        alternates: &[],
    },
    MapExercise {
        id: "oceania-countries",
        country_id: "world",
        title_msgid: N_("Countries of Oceania"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/oceania/countries.svg",
        regions: crate::region_names::OCEANIA_COUNTRIES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
];

static PORTUGAL_EXERCISES: &[MapExercise] = &[MapExercise {
    id: "districts",
    country_id: "portugal",
    title_msgid: N_("Districts"),
    title_context: None,
    svg_resource: "/io/github/nacho/mundi/maps/portugal/districts.svg",
    regions: crate::region_names::PORTUGAL_DISTRICTS,
    group: None,
    kind: ExerciseKind::Standard,
    alternates: &[],
}];

static POLAND_EXERCISES: &[MapExercise] = &[
    MapExercise {
        id: "voivodeships",
        country_id: "poland",
        title_msgid: N_("Voivodeships"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/poland/voivodeships.svg",
        regions: crate::region_names::POLAND_VOIVODESHIPS,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "voivodeship-capitals",
        country_id: "poland",
        title_msgid: N_("Capitals of Voivodeships"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/poland/voivodeship-capitals.svg",
        regions: crate::region_names::POLAND_VOIVODESHIP_CAPITALS,
        group: None,
        kind: ExerciseKind::Capitals,
        alternates: &[
            ("Toruń", "Bydgoszcz"),
            ("Zielona Góra", "Gorzów Wielkopolski"),
        ],
    },
];

static US_EXERCISES: &[MapExercise] = &[MapExercise {
    id: "states",
    country_id: "united_states",
    title_msgid: NC_("United States", "States"),
    title_context: Some("United States"),
    svg_resource: "/io/github/nacho/mundi/maps/united_states/states.svg",
    regions: crate::region_names::US_STATES,
    group: None,
    kind: ExerciseKind::Standard,
    alternates: &[],
}];

static BRAZIL_EXERCISES: &[MapExercise] = &[
    MapExercise {
        id: "states",
        country_id: "brazil",
        title_msgid: NC_("Brazil", "States"),
        title_context: Some("Brazil"),
        svg_resource: "/io/github/nacho/mundi/maps/brazil/states.svg",
        regions: crate::region_names::BRAZIL_STATES,
        group: None,
        kind: ExerciseKind::Standard,
        alternates: &[],
    },
    MapExercise {
        id: "state-capitals",
        country_id: "brazil",
        title_msgid: N_("State Capitals"),
        title_context: None,
        svg_resource: "/io/github/nacho/mundi/maps/brazil/state-capitals.svg",
        regions: crate::region_names::BRAZIL_STATE_CAPITALS,
        group: None,
        kind: ExerciseKind::Capitals,
        alternates: &[],
    },
];

/// All countries, with World first and the rest sorted by translated name.
pub fn countries() -> &'static [Country] {
    static SORTED: OnceLock<Vec<Country>> = OnceLock::new();
    SORTED.get_or_init(|| {
        let mut countries = COUNTRIES.to_vec();
        countries.sort_by_cached_key(|country| {
            (
                country.id != "world",
                glib::CollationKey::from(country.name()),
            )
        });
        countries
    })
}

static COUNTRIES: &[Country] = &[
    Country {
        id: "world",
        name_msgid: N_("World"),
        exercises: WORLD_EXERCISES,
    },
    Country {
        id: "france",
        name_msgid: N_("France"),
        exercises: FRANCE_EXERCISES,
    },
    Country {
        id: "germany",
        name_msgid: N_("Germany"),
        exercises: GERMANY_EXERCISES,
    },
    Country {
        id: "switzerland",
        name_msgid: N_("Switzerland"),
        exercises: SWITZERLAND_EXERCISES,
    },
    Country {
        id: "india",
        name_msgid: N_("India"),
        exercises: INDIA_EXERCISES,
    },
    Country {
        id: "italy",
        name_msgid: N_("Italy"),
        exercises: ITALY_EXERCISES,
    },
    Country {
        id: "japan",
        name_msgid: N_("Japan"),
        exercises: JAPAN_EXERCISES,
    },
    Country {
        id: "poland",
        name_msgid: N_("Poland"),
        exercises: POLAND_EXERCISES,
    },
    Country {
        id: "portugal",
        name_msgid: N_("Portugal"),
        exercises: PORTUGAL_EXERCISES,
    },
    Country {
        id: "spain",
        name_msgid: N_("Spain"),
        exercises: SPAIN_EXERCISES,
    },
    Country {
        id: "united_states",
        name_msgid: N_("United States"),
        exercises: US_EXERCISES,
    },
    Country {
        id: "brazil",
        name_msgid: N_("Brazil"),
        exercises: BRAZIL_EXERCISES,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn country(id: &str) -> &'static Country {
        countries()
            .iter()
            .find(|c| c.id == id)
            .unwrap_or_else(|| panic!("country '{id}' not found in registry"))
    }

    fn exercise(country_id: &str, exercise_id: &str) -> &'static MapExercise {
        country(country_id)
            .exercises
            .iter()
            .find(|e| e.id == exercise_id)
            .unwrap_or_else(|| panic!("exercise '{exercise_id}' not found for '{country_id}'"))
    }

    /// Reads an SVG resource from the repo (svg_resource is a GResource path
    /// like "/io/github/nacho/mundi/maps/germany/states.svg"; the on-disk file
    /// lives under resources/<same tail>).
    fn read_svg(svg_resource: &str) -> String {
        let tail = svg_resource
            .strip_prefix("/io/github/nacho/mundi/")
            .expect("unexpected svg_resource prefix");
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .join(tail);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
    }

    fn assert_ids_present(svg: &str, ids: impl IntoIterator<Item = String>) {
        for id in ids {
            let needle = format!("id=\"{id}\"");
            assert!(
                svg.contains(&needle),
                "SVG is missing element with {needle}"
            );
        }
    }

    #[test]
    fn germany_states_registered() {
        let ex = exercise("germany", "states");
        assert!(ex.kind == ExerciseKind::Standard);
        assert_eq!(ex.regions.len(), 16, "Germany should have 16 states");
    }

    #[test]
    fn germany_states_names_unique() {
        let mut names: Vec<&str> = crate::region_names::GERMANY_STATES
            .iter()
            .map(|(svg_id, _)| *svg_id)
            .collect();
        names.sort_unstable();
        let count = names.len();
        names.dedup();
        assert_eq!(names.len(), count, "duplicate state svg_id found");
    }

    #[test]
    fn germany_states_svg_ids_present() {
        let ex = exercise("germany", "states");
        let svg = read_svg(ex.svg_resource);
        assert_ids_present(
            &svg,
            ex.regions.iter().map(|(svg_id, _)| svg_id.to_string()),
        );
    }

    #[test]
    fn germany_capitals_registered() {
        let ex = exercise("germany", "state-capitals");
        assert!(ex.kind == ExerciseKind::Capitals);
        assert_eq!(
            ex.regions.len(),
            16,
            "Germany should have 16 state capitals"
        );
    }

    #[test]
    fn brazil_states_registered() {
        let ex = exercise("brazil", "states");
        assert!(ex.kind == ExerciseKind::Standard);
        assert_eq!(ex.regions.len(), 27, "Brazil should have 26 states + DF");
    }

    #[test]
    fn brazil_states_names_unique() {
        let mut names: Vec<&str> = crate::region_names::BRAZIL_STATES
            .iter()
            .map(|(svg_id, _)| *svg_id)
            .collect();
        names.sort_unstable();
        let count = names.len();
        names.dedup();
        assert_eq!(names.len(), count, "duplicate state svg_id found");
    }

    #[test]
    fn brazil_states_svg_ids_present() {
        let ex = exercise("brazil", "states");
        let svg = read_svg(ex.svg_resource);
        assert_ids_present(
            &svg,
            ex.regions.iter().map(|(svg_id, _)| svg_id.to_string()),
        );
    }

    #[test]
    fn brazil_state_capitals_registered() {
        let ex = exercise("brazil", "state-capitals");
        assert!(ex.kind == ExerciseKind::Capitals);
        assert_eq!(
            ex.regions.len(),
            27,
            "Brazil should have 27 state capitals (26 states + DF)"
        );
    }

    #[test]
    fn brazil_state_capitals_svg_ids_present() {
        let ex = exercise("brazil", "state-capitals");
        let svg = read_svg(ex.svg_resource);
        // Each capital dot must be present by its own id.
        assert_ids_present(&svg, ex.regions.iter().map(|(cap, _)| cap.to_string()));
        // Each state must have a background outline (_bg_<State>).
        assert_ids_present(
            &svg,
            crate::region_names::BRAZIL_STATES
                .iter()
                .map(|(state, _)| format!("_bg_{state}")),
        );
    }

    #[test]
    fn germany_capitals_svg_ids_present() {
        let ex = exercise("germany", "state-capitals");
        let svg = read_svg(ex.svg_resource);
        // Each capital dot must be present by its own id.
        assert_ids_present(&svg, ex.regions.iter().map(|(cap, _)| cap.to_string()));
        // Each state must have a background outline (_bg_<State>).
        assert_ids_present(
            &svg,
            crate::region_names::GERMANY_STATES
                .iter()
                .map(|(state, _)| format!("_bg_{state}")),
        );
    }

    #[test]
    fn italy_capitals_registered() {
        let ex = exercise("italy", "region-capitals");
        assert!(ex.kind == ExerciseKind::Capitals);
        assert_eq!(
            ex.regions.len(),
            20,
            "Italy should have 20 regional capitals"
        );
    }

    #[test]
    fn italy_capitals_svg_ids_present() {
        let ex = exercise("italy", "region-capitals");
        let svg = read_svg(ex.svg_resource);
        // Each capital dot must be present by its own id.
        assert_ids_present(&svg, ex.regions.iter().map(|(cap, _)| cap.to_string()));
        // Each region must have a background outline (_bg_<Region>).
        assert_ids_present(
            &svg,
            crate::region_names::ITALY_REGIONS
                .iter()
                .map(|(region, _)| format!("_bg_{region}")),
        );
    }

    #[test]
    fn italy_rivers_svg_ids_present() {
        let ex = exercise("italy", "rivers");
        assert_eq!(ex.regions.len(), 21, "Italy should have 21 rivers");
        let svg = read_svg(ex.svg_resource);
        // Each river must be a stroke path (_river_<Name>).
        assert_ids_present(
            &svg,
            ex.regions
                .iter()
                .map(|(river, _)| format!("_river_{river}")),
        );
        // Regions are decorative (__<Region>), like the Spain rivers map, so
        // the rivers are drawn in a different color than the land.
        assert_ids_present(
            &svg,
            crate::region_names::ITALY_REGIONS
                .iter()
                .map(|(region, _)| format!("__{region}")),
        );
    }

    #[test]
    fn italy_lakes_svg_ids_present() {
        let ex = exercise("italy", "lakes");
        assert_eq!(ex.regions.len(), 14, "Italy should have 14 lakes");
        let svg = read_svg(ex.svg_resource);
        // Every lake gets an arrow marker so even small ones are easy to find.
        assert!(svg.contains(r#"data-marker="arrow""#));
        // Each lake is a clickable region with its own id.
        assert_ids_present(&svg, ex.regions.iter().map(|(lake, _)| lake.to_string()));
        // Regions are decorative (__<Region>) so the lakes stand out.
        assert_ids_present(
            &svg,
            crate::region_names::ITALY_REGIONS
                .iter()
                .map(|(region, _)| format!("__{region}")),
        );
    }

    #[test]
    fn italy_mountains_svg_ids_present() {
        let ranges = exercise("italy", "mountain-ranges");
        assert_eq!(ranges.regions.len(), 9, "Italy should have 9 ranges");
        let svg = read_svg(ranges.svg_resource);
        // Crests along the border leave the land: draw them with a halo.
        assert!(svg.contains(r#"data-line-halo="true""#));
        // Ranges are drawn and clicked like rivers (_river_<Name>).
        assert_ids_present(
            &svg,
            ranges
                .regions
                .iter()
                .map(|(range, _)| format!("_river_{range}")),
        );

        let peaks = exercise("italy", "peaks");
        assert_eq!(peaks.regions.len(), 17, "Italy should have 17 peaks");
        let svg = read_svg(peaks.svg_resource);
        // Every peak or volcano is marked with a triangle.
        assert!(svg.contains(r#"data-marker="triangle""#));
        // Each peak or volcano is a dot with its own id.
        assert_ids_present(&svg, peaks.regions.iter().map(|(peak, _)| peak.to_string()));
    }

    #[test]
    fn italy_coasts_svg_ids_present() {
        // (exercise id, number of items, uses arrow markers, land prefix)
        for (id, count, arrows, land) in [
            ("seas", 6, false, "__"),
            ("islands", 12, true, "_bg_"),
            ("plains-hills", 14, false, "__"),
            ("gulfs-peninsulas", 23, true, "__"),
        ] {
            let ex = exercise("italy", id);
            assert_eq!(ex.regions.len(), count, "{id}: wrong number of items");
            let svg = read_svg(ex.svg_resource);
            assert_ids_present(&svg, ex.regions.iter().map(|(name, _)| name.to_string()));
            assert_eq!(
                svg.contains(r#"data-marker="arrow""#),
                arrows,
                "{id}: arrow markers"
            );
            // The land is not clickable, so only the quiz items are.
            assert_ids_present(
                &svg,
                crate::region_names::ITALY_REGIONS
                    .iter()
                    .map(|(region, _)| format!("{land}{region}")),
            );
        }
    }

    #[test]
    fn italy_region_borders() {
        // The regions are always outlined, except on the rivers map, where
        // they show only while the hint button is held down.
        for id in [
            "lakes",
            "mountain-ranges",
            "peaks",
            "seas",
            "plains-hills",
            "gulfs-peninsulas",
        ] {
            let svg = read_svg(exercise("italy", id).svg_resource);
            assert!(
                svg.contains(r#"data-region-borders="true""#),
                "{id}: region borders"
            );
        }
        let rivers = read_svg(exercise("italy", "rivers").svg_resource);
        assert!(rivers.contains(r#"data-region-hint="true""#));
    }

    #[test]
    fn spain_rivers_region_hint() {
        let ex = exercise("spain", "rivers");
        let svg = read_svg(ex.svg_resource);
        // The communities are decorative (__<Name>) and show only while the
        // hint button is held down.
        assert!(svg.contains(r#"data-region-hint="true""#));
        assert_ids_present(
            &svg,
            crate::region_names::SPAIN_COMMUNITIES
                .iter()
                .filter(|(community, _)| !matches!(*community, "Ceuta" | "Melilla"))
                .map(|(community, _)| format!("__{community}")),
        );
    }

    /// Ids of the land shapes drawn under the Spain physical maps: every
    /// community on the rivers map, plus Portugal.
    fn spain_land_ids(prefix: &str) -> Vec<String> {
        crate::region_names::SPAIN_COMMUNITIES
            .iter()
            .map(|(community, _)| *community)
            .filter(|community| !matches!(*community, "Ceuta" | "Melilla"))
            .chain(["Portugal"])
            .map(|name| format!("{prefix}{name}"))
            .collect()
    }

    #[test]
    fn spain_lakes_svg_ids_present() {
        let ex = exercise("spain", "lakes");
        assert_eq!(ex.regions.len(), 12, "Spain should have 12 lakes");
        let svg = read_svg(ex.svg_resource);
        // Every lake gets an arrow marker so even small ones are easy to find.
        assert!(svg.contains(r#"data-marker="arrow""#));
        assert!(svg.contains(r#"data-region-borders="true""#));
        // Each lake is a clickable region with its own id.
        assert_ids_present(&svg, ex.regions.iter().map(|(lake, _)| lake.to_string()));
        // Communities are decorative (__<Name>) so the lakes stand out.
        assert_ids_present(&svg, spain_land_ids("__"));
    }

    #[test]
    fn spain_mountains_svg_ids_present() {
        let ex = exercise("spain", "mountain-ranges");
        assert_eq!(ex.regions.len(), 10, "Spain should have 10 ranges");
        let svg = read_svg(ex.svg_resource);
        // Crests along the border leave the land: draw them with a halo.
        assert!(svg.contains(r#"data-line-halo="true""#));
        assert!(svg.contains(r#"data-region-borders="true""#));
        // Ranges are drawn and clicked like rivers (_river_<Name>).
        assert_ids_present(
            &svg,
            ex.regions
                .iter()
                .map(|(range, _)| format!("_river_{range}")),
        );
        assert_ids_present(&svg, spain_land_ids("__"));
    }

    #[test]
    fn spain_peaks_svg_ids_present() {
        let ex = exercise("spain", "peaks");
        assert_eq!(ex.regions.len(), 13, "Spain should have 13 peaks");
        let svg = read_svg(ex.svg_resource);
        // Every peak or volcano is marked with a triangle.
        assert!(svg.contains(r#"data-marker="triangle""#));
        assert!(svg.contains(r#"data-region-borders="true""#));
        // Each peak or volcano is a dot with its own id.
        assert_ids_present(&svg, ex.regions.iter().map(|(peak, _)| peak.to_string()));
        assert_ids_present(&svg, spain_land_ids("__"));
    }

    #[test]
    fn spain_seas_svg_ids_present() {
        let ex = exercise("spain", "seas");
        assert_eq!(ex.regions.len(), 6, "Spain should have 6 seas");
        let svg = read_svg(ex.svg_resource);
        assert!(!svg.contains("data-marker"));
        assert!(svg.contains(r#"data-region-borders="true""#));
        assert_ids_present(&svg, ex.regions.iter().map(|(sea, _)| sea.to_string()));
        // The land (communities, Portugal and North Africa) is not
        // clickable, so only the seas are.
        assert_ids_present(&svg, spain_land_ids("__"));
        assert_ids_present(&svg, ["__África".to_string()]);
    }

    #[test]
    fn galicia_islands_svg_ids_present() {
        let ex = exercise("spain", "galicia-islands");
        assert_eq!(ex.regions.len(), 9, "Galicia should have 9 islands");
        assert_eq!(ex.group, Some("Galicia"));
        let svg = read_svg(ex.svg_resource);
        assert!(svg.contains(r#"data-marker="arrow""#));
        assert_ids_present(&svg, ex.regions.iter().map(|(isle, _)| isle.to_string()));
        // The land is the four provinces as background outlines (_bg_<Name>),
        // not clickable.
        assert_ids_present(
            &svg,
            crate::region_names::GALICIA_PROVINCES
                .iter()
                .map(|(province, _)| format!("_bg_{province}")),
        );
    }

    #[test]
    fn spain_islands_svg_ids_present() {
        let ex = exercise("spain", "islands");
        assert_eq!(ex.regions.len(), 14, "Spain should have 14 islands");
        let svg = read_svg(ex.svg_resource);
        assert!(svg.contains(r#"data-marker="arrow""#));
        assert_ids_present(&svg, ex.regions.iter().map(|(isle, _)| isle.to_string()));
        // The land is a background outline (_bg_<Name>), not clickable.
        assert_ids_present(&svg, spain_land_ids("_bg_"));
    }

    #[test]
    fn spain_plains_hills_svg_ids_present() {
        let ex = exercise("spain", "plains-hills");
        assert_eq!(
            ex.regions.len(),
            11,
            "Spain should have 11 plains and hills"
        );
        let svg = read_svg(ex.svg_resource);
        assert!(!svg.contains("data-marker"));
        assert!(svg.contains(r#"data-region-borders="true""#));
        assert_ids_present(&svg, ex.regions.iter().map(|(area, _)| area.to_string()));
        // The land is not clickable, so only the plains and hills are.
        assert_ids_present(&svg, spain_land_ids("__"));
    }

    #[test]
    fn spain_gulfs_peninsulas_svg_ids_present() {
        let ex = exercise("spain", "gulfs-peninsulas");
        assert_eq!(ex.regions.len(), 14, "Spain should have 14 gulfs and capes");
        let svg = read_svg(ex.svg_resource);
        assert!(svg.contains(r#"data-marker="arrow""#));
        assert!(svg.contains(r#"data-region-borders="true""#));
        assert_ids_present(&svg, ex.regions.iter().map(|(name, _)| name.to_string()));
        // The land is not clickable, so only the gulfs and capes are.
        assert_ids_present(&svg, spain_land_ids("__"));
    }

    #[test]
    fn spain_arrow_directions_valid() {
        for ex in SPAIN_EXERCISES {
            let svg = read_svg(ex.svg_resource);
            for value in svg.split(r#"data-arrow=""#).skip(1) {
                let dir = &value[..value.find('"').unwrap()];
                assert!(
                    crate::map_widget::arrow_direction(dir).is_some(),
                    "{}: unknown data-arrow {dir:?}",
                    ex.id
                );
            }
        }
    }

    #[test]
    fn italy_arrow_directions_valid() {
        for ex in ITALY_EXERCISES {
            let svg = read_svg(ex.svg_resource);
            for value in svg.split(r#"data-arrow=""#).skip(1) {
                let dir = &value[..value.find('"').unwrap()];
                assert!(
                    crate::map_widget::arrow_direction(dir).is_some(),
                    "{}: unknown data-arrow {dir:?}",
                    ex.id
                );
            }
        }
    }
}

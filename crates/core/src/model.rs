/// A search for locations by name.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct LocationQuery {
    /// The text to search for, as a user typed it.
    pub text: String,
    /// The largest number of results wanted. Servers may return fewer, and
    /// [`Network::parse_locations`](crate::Network::parse_locations) cuts
    /// the list to it. EFA has no limit that works for every search, so
    /// the request carries none there and the server returns every match.
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub limit: Option<u32>,
    /// The kinds of location wanted. Empty asks for every kind. The request
    /// asks the server to filter, so `limit` counts what the server sends.
    /// MOTIS, HAFAS and the geocoder of an `OpenTripPlanner` network
    /// cannot ask for the kind [`LocationKind::Other`]: it is left out
    /// there, and a query for that kind alone is an
    /// [`Error::InvalidQuery`](crate::Error::InvalidQuery). That geocoder
    /// also has addresses and points of interest in one layer, so a search
    /// for one of the two returns both.
    #[cfg_attr(feature = "uniffi", uniffi(default = []))]
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(default, deserialize_with = "crate::wasm::or_default")
    )]
    pub kinds: Vec<LocationKind>,
}

impl<T: Into<String>> From<T> for LocationQuery {
    fn from(text: T) -> Self {
        Self::new(text)
    }
}

impl From<&Self> for LocationQuery {
    fn from(query: &Self) -> Self {
        query.clone()
    }
}

impl<T: Into<Place>> From<T> for DeparturesQuery {
    fn from(stop: T) -> Self {
        Self::new(stop)
    }
}

impl From<&Self> for DeparturesQuery {
    fn from(query: &Self) -> Self {
        query.clone()
    }
}

impl From<&Self> for TripsQuery {
    fn from(query: &Self) -> Self {
        query.clone()
    }
}

impl LocationQuery {
    /// A search for `text` without a limit, for every kind of location.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            limit: None,
            kinds: Vec::new(),
        }
    }

    /// Sets [`LocationQuery::kinds`].
    #[must_use]
    pub fn with_kinds(mut self, kinds: impl IntoIterator<Item = LocationKind>) -> Self {
        self.kinds = kinds.into_iter().collect();
        self
    }

    /// Sets [`LocationQuery::limit`].
    #[must_use]
    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// A search for the stops near a position.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct NearbyQuery {
    /// Where to look.
    pub position: Coordinate,
    /// How far from the position to look, in meters. 1000 m without it.
    /// MOTIS has no radius and returns only the nearest stops, 5 without a
    /// limit, so stops in the circle can be missing there.
    /// [`Coordinate::distance_meters`] tells how far one is.
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub radius_meters: Option<u32>,
    /// The largest number of stops wanted. Servers may return fewer, and
    /// [`Network::parse_nearby`](crate::Network::parse_nearby) cuts the
    /// list to it. Without it the server decides: MOTIS returns 5 and
    /// `OpenTripPlanner` 20, EFA every stop in the circle. MOTIS refuses a
    /// number above the maximum of the server.
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub limit: Option<u32>,
}

impl From<Coordinate> for NearbyQuery {
    fn from(position: Coordinate) -> Self {
        Self::new(position)
    }
}

impl From<&Self> for NearbyQuery {
    fn from(query: &Self) -> Self {
        query.clone()
    }
}

impl NearbyQuery {
    /// A search around `position` within 1000 m, for as many stops as the
    /// server returns on its own.
    #[must_use]
    pub fn new(position: Coordinate) -> Self {
        Self {
            position,
            radius_meters: None,
            limit: None,
        }
    }

    /// Sets [`NearbyQuery::radius_meters`].
    #[must_use]
    pub fn with_radius_meters(mut self, radius_meters: u32) -> Self {
        self.radius_meters = Some(radius_meters);
        self
    }

    /// Sets [`NearbyQuery::limit`].
    #[must_use]
    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// The radius to ask with.
    pub(crate) fn radius(&self) -> u32 {
        self.radius_meters.unwrap_or(1000)
    }

    /// The radius for a server built on EFA, which measures it on a
    /// Mercator map: its meters shrink with the cosine of the latitude, so
    /// 1000 of them are 630 m in Dresden.
    pub(crate) fn mercator_radius(&self) -> u32 {
        let stretched = f64::from(self.radius()) / self.position.latitude.to_radians().cos();
        // Near a pole the circle covers the map.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped"
        )]
        let radius = stretched.ceil().clamp(0.0, f64::from(u32::MAX)) as u32;
        radius
    }
}

/// A place a trip can start or end at.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Location {
    /// Identifies the location on the network that returned it. Other
    /// networks do not understand it.
    pub id: String,
    /// The identifiers of the location that are shared across networks.
    /// Empty if the server sends none in a scheme this crate knows.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(default, deserialize_with = "crate::wasm::or_default")
    )]
    pub global_ids: Vec<GlobalId>,
    /// What kind of place this is.
    pub kind: LocationKind,
    /// The name, without the locality where the server tells them apart.
    pub name: String,
    /// The town or city the location is in.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub locality: Option<String>,
    /// The position.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub coordinate: Option<Coordinate>,
    /// The IANA name of the time zone the location is in, e.g.
    /// `Europe/Berlin`, for showing times there, as
    /// [`Location::local_time`] does. MOTIS sends it, and
    /// `OpenTripPlanner` for stops in departures and trips; otherwise it is
    /// [`Network::timezone`](crate::Network::timezone).
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub timezone: Option<String>,
    /// The [`Network::id`](crate::Network::id) of the network that returned
    /// the location. Its `id` belongs to that network;
    /// [`Network::place`](crate::Network::place) and
    /// [`Network::stop_id`](crate::Network::stop_id) translate the location
    /// for another one. A location without a network, such as one an
    /// application built itself, is treated as one from another network.
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub network: Option<String>,
}

impl Location {
    /// The stations this location belongs to, one for each of
    /// [`Location::global_ids`]. A station and its platforms share them, so
    /// they tell whether two networks mean the same station.
    #[must_use]
    pub fn station_ids(&self) -> Vec<GlobalId> {
        self.global_ids.iter().map(GlobalId::station).collect()
    }

    /// Whether the two locations are the same station or parts of it, by
    /// their [`Location::station_ids`]. `false` if either has no global ID,
    /// even for two stops of one network.
    #[must_use]
    pub fn same_station(&self, other: &Self) -> bool {
        let stations = other.station_ids();
        self.station_ids().iter().any(|id| stations.contains(id))
    }
}

/// An identifier of a stop that is shared across networks.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct GlobalId {
    /// The scheme that gives the value its meaning.
    pub scheme: IdScheme,
    /// The identifier.
    pub value: String,
}

/// A scheme of identifiers for stops that several networks use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub enum IdScheme {
    /// IFOPT, the European standard for the identification of fixed
    /// objects in public transport: a country code, then parts separated by
    /// colons. The German DHID follows it: `de:14612:28` for a station,
    /// `de:14612:28:3:2` for one of its platforms.
    Ifopt,
}

impl GlobalId {
    /// `id` as an IFOPT ID, if it has the layout of one: a country code, two
    /// numbers, then up to two more parts for area and platform.
    pub(crate) fn ifopt(id: &str) -> Option<Self> {
        let parts: Vec<&str> = id.split(':').collect();
        let [country, region, stop, rest @ ..] = parts.as_slice() else {
            return None;
        };
        let is_number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        let valid = country.len() == 2
            && country.bytes().all(|b| b.is_ascii_lowercase())
            && is_number(region)
            && is_number(stop)
            && rest.len() <= 2
            && rest.iter().all(|part| !part.is_empty());
        valid.then(|| Self {
            scheme: IdScheme::Ifopt,
            value: id.to_owned(),
        })
    }

    /// The station the stop belongs to, in the same scheme.
    fn station(&self) -> Self {
        let parts = match self.scheme {
            IdScheme::Ifopt => 3,
        };
        let end = self
            .value
            .match_indices(':')
            .nth(parts - 1)
            .map_or(self.value.len(), |(index, _)| index);
        Self {
            scheme: self.scheme,
            value: self.value.get(..end).unwrap_or(&self.value).to_owned(),
        }
    }
}

/// The kind of a [`Location`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub enum LocationKind {
    /// A stop or station.
    Stop,
    /// A street or street address.
    Address,
    /// A point of interest.
    Poi,
    /// Anything else, such as a locality.
    Other,
}

/// A WGS 84 position in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Coordinate {
    /// Latitude, positive to the north.
    pub latitude: f64,
    /// Longitude, positive to the east.
    pub longitude: f64,
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
impl Coordinate {
    /// The distance to another position in meters, along the surface of
    /// the earth as a sphere. NaN if either position is not on the globe.
    #[must_use]
    pub fn distance_meters(&self, other: Coordinate) -> f64 {
        const EARTH_RADIUS: f64 = 6_371_008.8;
        let (from, to) = (self.latitude.to_radians(), other.latitude.to_radians());
        let longitudes = (other.longitude - self.longitude).to_radians();
        // The haversine formula, which stays exact for short distances.
        let half_chord = ((to - from) / 2.0).sin().powi(2)
            + from.cos() * to.cos() * (longitudes / 2.0).sin().powi(2);
        // `clamp` keeps a NaN, so a position that is none gives no distance.
        2.0 * EARTH_RADIUS * half_chord.sqrt().clamp(0.0, 1.0).asin()
    }
}

impl Coordinate {
    /// The position if it is on the globe.
    pub(crate) fn checked(self) -> Result<Self, crate::Error> {
        if (-90.0..=90.0).contains(&self.latitude) && (-180.0..=180.0).contains(&self.longitude) {
            Ok(self)
        } else {
            Err(crate::Error::InvalidQuery {
                message: "the coordinate is not on the globe".to_owned(),
            })
        }
    }
}

/// An instant in UTC. [`Location::local_time`] gives it as the clocks at a
/// stop show it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "unstable-wasm", derive(tsify::Tsify), tsify(type = "Date"))]
pub struct Timestamp {
    /// Seconds since 1970-01-01T00:00:00Z.
    pub unix_seconds: i64,
}

/// A time on the clocks at a place, from [`Location::local_time`]. It
/// prints as the time of day, such as `14:08`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(tsify::Tsify),
    tsify(type = "string")
)]
pub struct LocalTime {
    /// The year.
    pub year: u16,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day of the month, 1 to 31.
    pub day: u8,
    /// The hour, 0 to 23.
    pub hour: u8,
    /// The minute.
    pub minute: u8,
    /// The second.
    pub second: u8,
    /// What the clocks there are ahead of UTC, in seconds. Negative to the
    /// west.
    pub utc_offset_seconds: i32,
}

impl std::fmt::Display for LocalTime {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:02}:{:02}", self.hour, self.minute)
    }
}

/// A request for the next departures at a stop.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct DeparturesQuery {
    /// The stop: its [`Location::id`] on the network that is asked, or a
    /// location of any network. A position is not a stop.
    pub stop: Place,
    /// The time from which on departures are wanted. `None` means now, as
    /// the server sees it. With a time, parsing leaves out the ones
    /// expected before its minute; without one it leaves out nothing.
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub time: Option<Timestamp>,
    /// The largest number of departures wanted. Servers may return fewer,
    /// and parsing cuts the list to it. `None` leaves the number to the server.
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub limit: Option<u32>,
}

impl DeparturesQuery {
    /// The next departures at `stop` from now on. The stop is an ID, a
    /// [`Location`] or a [`Place`].
    pub fn new(stop: impl Into<Place>) -> Self {
        Self {
            stop: stop.into(),
            time: None,
            limit: None,
        }
    }

    /// Sets [`DeparturesQuery::time`].
    #[must_use]
    pub fn with_time(mut self, time: Timestamp) -> Self {
        self.time = Some(time);
        self
    }

    /// Sets [`DeparturesQuery::limit`].
    #[must_use]
    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// One vehicle leaving a stop.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Departure {
    /// Where the vehicle leaves from. Servers name the platform here where
    /// they have one in their data and the station otherwise, so compare
    /// stops by [`Location::station_ids`].
    pub stop: Location,
    /// The line the vehicle runs on.
    pub line: Line,
    /// Where the vehicle is headed, as shown on it.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub direction: Option<String>,
    /// The departure time according to the timetable.
    pub scheduled_time: Timestamp,
    /// The predicted departure time, which can be earlier than scheduled.
    /// `None` if the server has no prediction; a vehicle that is on time has
    /// the scheduled time here.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub realtime_time: Option<Timestamp>,
    /// The platform according to the timetable.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub scheduled_platform: Option<String>,
    /// The platform the vehicle leaves from as far as the server knows now.
    /// It equals the scheduled one unless the platform changed.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub realtime_platform: Option<String>,
    /// Whether the departure does not take place.
    pub cancelled: bool,
    /// What the server says about it: disruptions and hints. Empty if it
    /// says nothing.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(default, deserialize_with = "crate::wasm::or_default")
    )]
    pub remarks: Vec<Remark>,
    /// Names the run of the vehicle for
    /// [`Network::journey_request`](crate::Network::journey_request).
    /// `None` if the server does not name the run. The text is made for
    /// the network it came from and has no meaning elsewhere; a server
    /// knows a run for about a day.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub journey_id: Option<String>,
}

/// A text that a server sends with a departure or with a leg of a trip.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Remark {
    /// What the text is about.
    pub kind: RemarkKind,
    /// A short headline.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub title: Option<String>,
    /// The message as plain text, in the language the server answers in,
    /// see [`Network::language`](crate::Network::language). Paragraphs are
    /// separated by line breaks, and a link is followed by its target in
    /// brackets. At least one of `title` and `text` is set.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub text: Option<String>,
    /// A page with more about it.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub url: Option<String>,
    /// The identifier that the server gives the message. The same message
    /// comes with every departure and leg it is about, so this tells an
    /// application which ones to show once. `None` for a hint.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub id: Option<String>,
    /// The code that the server has for a hint of this kind, such as
    /// `A__KL` or `FK`, for an application that shows an icon for the ones
    /// it knows. Operators define their own codes, so the same property has
    /// another code on another network. `None` for a disruption.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub code: Option<String>,
    /// From when the message holds, if the server says so.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub valid_from: Option<Timestamp>,
    /// Until when the message holds, if the server says so. Servers write a
    /// date centuries ahead for a message without an end.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub valid_until: Option<Timestamp>,
}

impl Remark {
    /// A fixed property of a ride, with the code of the server for it.
    pub(crate) fn hint(text: String, code: Option<String>) -> Self {
        Self {
            kind: RemarkKind::Hint,
            text: Some(text),
            code: code
                .map(|code| code.trim().to_owned())
                .filter(|code| !code.is_empty()),
            ..Self::disruption()
        }
    }

    /// A message from the incident system, with nothing set yet.
    pub(crate) fn disruption() -> Self {
        Self {
            kind: RemarkKind::Disruption,
            title: None,
            text: None,
            url: None,
            id: None,
            code: None,
            valid_from: None,
            valid_until: None,
        }
    }

    /// The remark, or `None` if it says nothing.
    pub(crate) fn if_any(self) -> Option<Self> {
        (self.title.is_some() || self.text.is_some()).then_some(self)
    }
}

/// The text of a message without the HTML that servers often write it in,
/// or `None` if nothing is left of it. Text without tags and entities is
/// kept as it is: the conversion would join its lines and take `<words>`
/// for tags.
pub(crate) fn plain_text(text: &str) -> Option<String> {
    let text = if looks_like_html(text) {
        let converted = nanohtml2text::html2text(text);
        // Servers pad with lines that hold only a no-break space.
        let mut lines: Vec<&str> = Vec::new();
        for line in converted.lines().map(str::trim) {
            if !(line.is_empty() && lines.last().is_none_or(|last| last.is_empty())) {
                lines.push(line);
            }
        }
        lines.join("\n").replace('\u{a0}', " ")
    } else {
        text.replace("\r\n", "\n")
    };
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Whether the text holds a tag such as `<p>` or `</a>`, or an entity such
/// as `&nbsp;`.
fn looks_like_html(text: &str) -> bool {
    let name = |rest: &str, more: &[char]| {
        let end = rest
            .find(|character: char| {
                !character.is_ascii_alphanumeric() && !more.contains(&character)
            })
            .unwrap_or(rest.len());
        (end > 0).then(|| rest.get(end..).unwrap_or_default().chars().next())
    };
    let tag = text.match_indices('<').any(|(start, _)| {
        let rest = text.get(start + 1..).unwrap_or_default();
        let rest = rest.strip_prefix('/').unwrap_or(rest);
        rest.starts_with(|character: char| character.is_ascii_alphabetic())
            && matches!(name(rest, &[]), Some(Some('>' | '/' | ' ')))
            && rest.contains('>')
    });
    let entity = text.match_indices('&').any(|(start, _)| {
        let rest = text.get(start + 1..).unwrap_or_default();
        matches!(name(rest, &['#']), Some(Some(';')))
    });
    tag || entity
}

/// What a [`Remark`] is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub enum RemarkKind {
    /// A message from the operator about something out of the ordinary,
    /// such as a closed road, a broken elevator or a cancelled stop.
    Disruption,
    /// A fixed property of the ride, such as air conditioning or how to
    /// board with a wheelchair.
    Hint,
}

/// The members that a departure, an arrival and an end of a leg share:
/// each is a vehicle at a stop with a scheduled and maybe a predicted time
/// and platform.
macro_rules! at_a_stop {
    ($type:ident) => {
        #[cfg_attr(feature = "uniffi", uniffi::export)]
        impl $type {
            /// The predicted time if there is one, otherwise the scheduled
            /// time.
            #[must_use]
            pub fn expected_time(&self) -> Timestamp {
                self.realtime_time.unwrap_or(self.scheduled_time)
            }

            /// The scheduled time on the clocks at the stop. `None` where
            /// [`Location::local_time`] is, such as for a stop without a
            /// known time zone.
            #[must_use]
            pub fn local_scheduled_time(&self) -> Option<LocalTime> {
                self.stop.local_time(self.scheduled_time)
            }

            /// The expected time on the clocks at the stop, with the same
            /// rule for `None`.
            #[must_use]
            pub fn local_expected_time(&self) -> Option<LocalTime> {
                self.stop.local_time(self.expected_time())
            }

            /// How late the vehicle is, in seconds. Negative if it is
            /// early, zero if it is on time, `None` without real-time data.
            #[must_use]
            pub fn delay_seconds(&self) -> Option<i64> {
                let predicted = self.realtime_time?.unix_seconds;
                Some(predicted.saturating_sub(self.scheduled_time.unix_seconds))
            }
        }

        impl $type {
            /// The platform to show: the one the server knows now if there
            /// is one, otherwise the one of the timetable.
            #[must_use]
            pub fn platform(&self) -> Option<&str> {
                self.realtime_platform
                    .as_deref()
                    .or(self.scheduled_platform.as_deref())
            }
        }
    };
}

at_a_stop!(Departure);
at_a_stop!(Arrival);
at_a_stop!(LegEnd);

/// A vehicle arriving at a stop. The fields follow the same rules as those
/// of a [`Departure`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Arrival {
    /// The stop or platform the vehicle arrives at.
    pub stop: Location,
    /// The line the vehicle runs on.
    pub line: Line,
    /// Where the vehicle comes from, as the server names it. `None` if the
    /// server does not say, as on `OpenTripPlanner`.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub origin: Option<String>,
    /// The arrival time according to the timetable.
    pub scheduled_time: Timestamp,
    /// The predicted arrival time.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub realtime_time: Option<Timestamp>,
    /// The platform according to the timetable.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub scheduled_platform: Option<String>,
    /// The platform the server knows now.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub realtime_platform: Option<String>,
    /// Whether the arrival does not take place.
    pub cancelled: bool,
    /// What the server says about it: disruptions and hints. Empty if it
    /// says nothing.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(default, deserialize_with = "crate::wasm::or_default")
    )]
    pub remarks: Vec<Remark>,
    /// Names the run of the vehicle for
    /// [`Network::journey_request`](crate::Network::journey_request).
    /// `None` if the server does not name the run. The text is made for
    /// the network it came from and has no meaning elsewhere; a server
    /// knows a run for about a day.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub journey_id: Option<String>,
}

/// Which side of the vehicles at a stop an answer lists. The parsers read
/// both into a [`Departure`], with the origin as its direction for
/// arrivals, which [`Arrival::read_as_departure`] turns around.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Board {
    Departures,
    Arrivals,
}

impl Arrival {
    pub(crate) fn read_as_departure(read: Departure) -> Self {
        Self {
            stop: read.stop,
            line: read.line,
            origin: read.direction,
            scheduled_time: read.scheduled_time,
            realtime_time: read.realtime_time,
            scheduled_platform: read.scheduled_platform,
            realtime_platform: read.realtime_platform,
            cancelled: read.cancelled,
            remarks: read.remarks,
            journey_id: read.journey_id,
        }
    }
}

/// A line of a public transport network.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Line {
    /// The short name shown on vehicles, e.g. `7`, `S1` or `RE13`. Trains
    /// without a line have their category and number here, e.g. `ICE 1652`.
    pub name: String,
    /// The kind of vehicle.
    pub mode: Mode,
    /// The server's own name for the kind of vehicle, e.g. `Straßenbahn` or
    /// `PlusBus`. It can be finer than [`Mode`].
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub product: Option<String>,
    /// The name of the company that runs the line.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub operator: Option<String>,
    /// The color the server shows the line in, as the background of its
    /// name. `None` if the server names none: EFA, TRIAS and OJP never do.
    /// Some HAFAS servers have one color for all lines of a kind.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub color: Option<Rgb>,
    /// The color of the line's name on [`Line::color`]. A server can name
    /// one of the two without the other.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub text_color: Option<Rgb>,
}

/// A color in sRGB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Rgb {
    /// Red, from 0 to 255.
    pub red: u8,
    /// Green, from 0 to 255.
    pub green: u8,
    /// Blue, from 0 to 255.
    pub blue: u8,
}

impl Rgb {
    /// The color that six hexadecimal digits name, such as `e5005a`. `None`
    /// for any other text.
    pub(crate) fn from_hex(digits: &str) -> Option<Self> {
        // The parser of numbers would take a sign as well.
        if digits.len() != 6 || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
        Some(Self { red, green, blue })
    }
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
impl Rgb {
    /// The color as CSS writes it, e.g. `#e5005a`.
    #[must_use]
    pub fn hex(&self) -> String {
        let Self { red, green, blue } = self;
        format!("#{red:02x}{green:02x}{blue:02x}")
    }
}

/// The kind of vehicle that serves a [`Line`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub enum Mode {
    /// A high-speed train, e.g. ICE or TGV.
    HighSpeedTrain,
    /// A long-distance train, e.g. IC or EC.
    LongDistanceTrain,
    /// A long-distance night train.
    NightTrain,
    /// A regional train.
    RegionalTrain,
    /// A suburban train, e.g. S-Bahn or RER.
    SuburbanTrain,
    /// A subway or metro.
    Subway,
    /// A tram or light rail.
    Tram,
    /// A local or regional bus.
    Bus,
    /// A long-distance bus.
    Coach,
    /// A ferry or other boat.
    Ferry,
    /// A cable car or aerial lift.
    CableCar,
    /// A funicular or rack railway.
    Funicular,
    /// A service that runs on demand, e.g. a shared taxi.
    OnDemand,
    /// A flight.
    Airplane,
    /// Anything else.
    Other,
}

/// A request for trips from one place to another.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct TripsQuery {
    /// Where the trip starts.
    pub origin: Place,
    /// Where the trip ends.
    pub destination: Place,
    /// When to leave or arrive. `None` means leaving now.
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub time: Option<TripTime>,
    /// How many trips are wanted. An answer of EFA, TRIAS or OJP is cut to
    /// it, see [`Network::parse_trips`](crate::Network::parse_trips). The
    /// other servers treat it as a guide and may return more or fewer, so
    /// cut the list where a fixed number matters.
    /// `None` leaves the number to the server.
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub limit: Option<u32>,
    /// Continues an earlier search: [`Trips::earlier`] or [`Trips::later`]
    /// of its result, set on the query that led to it. On EFA, TRIAS and
    /// OJP the page takes the place of [`TripsQuery::time`]; the other
    /// protocols continue the search the reference came from. A
    /// reference is only good for the network it came from, and its text
    /// has no meaning to rely on.
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub page: Option<String>,
}

/// What the references that [`Trips::paged_by_time`] makes start with.
const LATER: &str = "departure:";
const EARLIER: &str = "arrival:";

impl TripsQuery {
    /// Trips from `origin` to `destination` that leave now. Each end is
    /// an ID, a [`Coordinate`], a [`Location`] or a [`Place`].
    #[must_use]
    pub fn new(origin: impl Into<Place>, destination: impl Into<Place>) -> Self {
        Self {
            origin: origin.into(),
            destination: destination.into(),
            time: None,
            limit: None,
            page: None,
        }
    }

    /// Sets [`TripsQuery::page`].
    #[must_use]
    pub fn with_page(mut self, reference: impl Into<String>) -> Self {
        self.page = Some(reference.into());
        self
    }

    /// The time to search at on a protocol without page references of its
    /// own: the one a reference of [`Trips::paged_by_time`] holds, otherwise
    /// the one of the query.
    pub(crate) fn paged_time(&self) -> Result<Option<TripTime>, crate::Error> {
        Ok(match self.time_page()?.map(|page| page.time) {
            // To the end of the minute: a server that counts in minutes
            // would leave out a trip that arrives within it.
            Some(TripTime::ArriveBy(time)) => Some(TripTime::ArriveBy(Timestamp {
                unix_seconds: time.unix_seconds.saturating_add(59).div_euclid(60) * 60,
            })),
            Some(time) => Some(time),
            None => self.time,
        })
    }

    /// The number of trips to ask for on such a protocol: the server
    /// repeats the trips of the page before, which do not count.
    pub(crate) fn paged_limit(&self) -> Result<Option<u32>, crate::Error> {
        let shown = self.time_page()?.map_or(0, |page| page.shown.len());
        let shown = u32::try_from(shown).unwrap_or(u32::MAX);
        Ok(self.limit.map(|limit| limit.saturating_add(shown)))
    }

    /// What a reference of [`Trips::paged_by_time`] holds.
    fn time_page(&self) -> Result<Option<TimePage>, crate::Error> {
        let Some(page) = &self.page else {
            return Ok(None);
        };
        let read = |rest: &str, later: bool| {
            // Without the second part in a reference of version 0.2.
            let (time, shown) = rest.split_once(':').unwrap_or((rest, ""));
            let time = Timestamp {
                unix_seconds: time.parse().ok()?,
            };
            let shown = shown.split(',').filter(|trip| !trip.is_empty());
            Some(TimePage {
                time: if later {
                    TripTime::DepartAt(time)
                } else {
                    TripTime::ArriveBy(time)
                },
                shown: shown
                    .map(|trip| u64::from_str_radix(trip, 16).ok())
                    .collect::<Option<_>>()?,
            })
        };
        let later = page.strip_prefix(LATER).and_then(|rest| read(rest, true));
        let earlier = page
            .strip_prefix(EARLIER)
            .and_then(|rest| read(rest, false));
        later
            .or(earlier)
            .map(Some)
            .ok_or_else(|| crate::Error::InvalidQuery {
                message: "the page is not a reference from this network".to_owned(),
            })
    }

    /// Asks for trips that leave at `time` or later.
    #[must_use]
    pub fn with_departure(mut self, time: Timestamp) -> Self {
        self.time = Some(TripTime::DepartAt(time));
        self
    }

    /// Asks for trips that arrive at `time` or earlier.
    #[must_use]
    pub fn with_arrival(mut self, time: Timestamp) -> Self {
        self.time = Some(TripTime::ArriveBy(time));
        self
    }

    /// Sets [`TripsQuery::limit`].
    #[must_use]
    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// A place as a request names it: what is left of a [`Place`] once the
/// network has translated a location.
pub(crate) enum Target {
    Id(String),
    Coordinate(Coordinate),
}

impl Place {
    /// The place as `network` can name it in a trip request, with a
    /// coordinate checked to be on the globe.
    pub(crate) fn target(&self, network: &crate::Network) -> Result<Target, crate::Error> {
        let invalid = |message: &str| crate::Error::InvalidQuery {
            message: message.to_owned(),
        };
        match self {
            Self::Id(id) => Ok(Target::Id(id.clone())),
            Self::Coordinate(coordinate) => Ok(Target::Coordinate(coordinate.checked()?)),
            Self::Location(location) => network
                .place(location)
                .ok_or_else(|| {
                    invalid(&format!(
                        "{} cannot name the location {}: it has neither a stop ID that the \
                         network takes nor a coordinate",
                        network.id, location.name
                    ))
                })?
                .target(network),
        }
    }

    /// The place as the ID of a stop that `network` can ask departures
    /// for.
    pub(crate) fn stop_id(&self, network: &crate::Network) -> Result<String, crate::Error> {
        let invalid = |message: &str| crate::Error::InvalidQuery {
            message: message.to_owned(),
        };
        match self {
            Self::Id(id) => Ok(id.clone()),
            Self::Coordinate(_) => Err(invalid("departures need a stop, not a position")),
            Self::Location(location) => network.stop_id(location).ok_or_else(|| {
                invalid(&format!(
                    "{} cannot name the location {} as a stop: it is no stop, or it comes from \
                     another network and has no global ID that this one takes",
                    network.id, location.name
                ))
            }),
        }
    }
}

impl From<&str> for Place {
    fn from(id: &str) -> Self {
        Self::Id(id.to_owned())
    }
}

impl From<&String> for Place {
    fn from(id: &String) -> Self {
        Self::Id(id.clone())
    }
}

impl From<&Self> for Place {
    fn from(place: &Self) -> Self {
        place.clone()
    }
}

impl From<String> for Place {
    fn from(id: String) -> Self {
        Self::Id(id)
    }
}

impl From<Coordinate> for Place {
    fn from(coordinate: Coordinate) -> Self {
        Self::Coordinate(coordinate)
    }
}

impl From<Location> for Place {
    fn from(location: Location) -> Self {
        Self::Location(location)
    }
}

impl From<&Location> for Place {
    fn from(location: &Location) -> Self {
        Self::Location(location.clone())
    }
}

/// A place in a query: the stop of a [`DeparturesQuery`] or one end of a
/// trip in a [`TripsQuery`]. An ID, a position and a location convert into
/// it.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
// Read by hand in wasm.rs, so that an object is told apart by its keys.
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, tsify::Tsify),
    serde(untagged)
)]
pub enum Place {
    /// A [`Location::id`] from the same network, or another ID the network
    /// understands.
    Id(String),
    /// A position, such as where the user is. Departures need a stop, so a
    /// position is an [`Error::InvalidQuery`](crate::Error::InvalidQuery)
    /// there.
    Coordinate(Coordinate),
    /// A location from a search, a departure or a trip, of this network or
    /// another. The network that is asked translates it with
    /// [`Network::stop_id`](crate::Network::stop_id) for departures and
    /// [`Network::place`](crate::Network::place) for trips. A location it
    /// cannot name is an
    /// [`Error::InvalidQuery`](crate::Error::InvalidQuery).
    Location(Location),
}

/// The time a [`TripsQuery`] is bound to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub enum TripTime {
    /// Leave at this time or later.
    DepartAt(Timestamp),
    /// Arrive at this time or earlier.
    ArriveBy(Timestamp),
}

/// The answer to a [`TripsQuery`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Trips {
    /// The trips, in the order the server ranks them.
    pub trips: Vec<Trip>,
    /// A reference for the trips before these, for [`TripsQuery::page`].
    /// `None` if the server sent none or, on a protocol without references
    /// of its own, if there are no trips to continue from. The trips of an
    /// earlier page are in the same order as these, so they belong in
    /// front of them as a whole.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub earlier: Option<String>,
    /// A reference for the trips after these, with the same rules. An
    /// `OpenTripPlanner` answer can have no trips and only this reference,
    /// see [`Network::next_window`](crate::Network::next_window).
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub later: Option<String>,
}

/// A page of a protocol without page references of its own.
struct TimePage {
    /// Where the search goes on: at the departure of the last trip of the
    /// page before, or at the arrival of its first.
    time: TripTime,
    /// The trips of the page before, each as [`Trip::identity`]. The
    /// server answers with those at `time` again.
    shown: Vec<u64>,
}

impl Trips {
    /// The trips of an answer to `query` with references made from their
    /// times, for protocols that have none. A later page starts at the
    /// time the last of these trips leaves, an earlier one at the time the
    /// first arrives, and the reference names the trips, so that this
    /// function can leave them out of the next answer. Starting a minute
    /// further on would lose a trip that leaves within that minute.
    ///
    /// The answer is cut to the limit of the query from the far side of
    /// the search: a server may add trips hours away, which would move
    /// the next page past everything between.
    pub(crate) fn paged_by_time(
        mut trips: Vec<Trip>,
        query: &TripsQuery,
    ) -> Result<Self, crate::Error> {
        let departure = |trip: &Trip| trip.departure().expected_time().unix_seconds;
        let arrival = |trip: &Trip| trip.arrival().expected_time().unix_seconds;
        let answered = !trips.is_empty();
        let page = query.time_page()?;
        // Servers count in minutes, so a page starts with its minute.
        let start_of_minute = |time: i64| time.div_euclid(60) * 60;
        let end_of_minute = |time: i64| start_of_minute(time.saturating_add(59));
        if let Some(page) = &page {
            trips.retain(|trip| {
                let on_this_side = match page.time {
                    TripTime::DepartAt(time) => {
                        departure(trip) >= start_of_minute(time.unix_seconds)
                    }
                    TripTime::ArriveBy(time) => arrival(trip) <= end_of_minute(time.unix_seconds),
                };
                on_this_side && !page.shown.contains(&trip.identity())
            });
        }
        // Smaller for a trip nearer to the time of the search.
        let backwards = matches!(query.paged_time()?, Some(TripTime::ArriveBy(_)));
        let distance = |trip: &Trip| {
            if backwards {
                arrival(trip).saturating_neg()
            } else {
                departure(trip)
            }
        };
        let limit = query.limit.and_then(|limit| usize::try_from(limit).ok());
        let mut distances: Vec<i64> = trips.iter().map(distance).collect();
        distances.sort_unstable();
        let farthest = limit.and_then(|limit| distances.get(limit.checked_sub(1)?));
        if let (Some(limit), Some(&farthest)) = (limit, farthest) {
            // Of several trips at the farthest time, the first ones stay.
            let nearer = distances.iter().filter(|&&time| time < farthest).count();
            let mut room = limit.saturating_sub(nearer);
            trips.retain(|trip| {
                let keep = distance(trip) < farthest || (distance(trip) == farthest && room > 0);
                room -= usize::from(keep && distance(trip) == farthest);
                keep
            });
        }
        let mut later = trips.iter().map(departure).max();
        let mut earlier = trips.iter().map(arrival).min();
        // Every trip was on the page before: the search moves on a minute,
        // the unit the servers count in.
        if answered && trips.is_empty() {
            match page.as_ref().map(|page| page.time) {
                Some(TripTime::DepartAt(time)) => {
                    later = Some(time.unix_seconds.saturating_add(60));
                }
                Some(TripTime::ArriveBy(time)) => {
                    earlier = Some(time.unix_seconds.saturating_sub(60));
                }
                None => {}
            }
        }
        // The trips that the server answers with again: those within the
        // minute the next page starts in. If that is the minute this page
        // started in, the trips of the pages before it are among them.
        let before = |next: i64, forwards: bool| {
            let same_minute = match page.as_ref().map(|page| page.time) {
                Some(TripTime::DepartAt(time)) if forwards => {
                    start_of_minute(time.unix_seconds) == start_of_minute(next)
                }
                Some(TripTime::ArriveBy(time)) if !forwards => {
                    end_of_minute(time.unix_seconds) == end_of_minute(next)
                }
                _ => false,
            };
            let before = page.as_ref().filter(|_| same_minute);
            before.map_or_else(Vec::new, |page| page.shown.clone())
        };
        let shown = |before: Vec<u64>, within: &dyn Fn(&Trip) -> bool| {
            let shown = trips.iter().filter(|trip| within(trip)).map(Trip::identity);
            let shown: Vec<_> = before
                .into_iter()
                .chain(shown)
                .map(|trip| format!("{trip:x}"))
                .collect();
            shown.join(",")
        };
        let later = later.map(|time| {
            let minute = start_of_minute(time);
            let shown = shown(before(time, true), &|trip| departure(trip) >= minute);
            format!("{LATER}{time}:{shown}")
        });
        let earlier = earlier.map(|time| {
            let minute = end_of_minute(time);
            let shown = shown(before(time, false), &|trip| arrival(trip) <= minute);
            format!("{EARLIER}{time}:{shown}")
        });
        Ok(Self {
            trips,
            earlier,
            later,
        })
    }
}

/// One way to get from the start to the destination.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Trip {
    /// The parts of the trip in the order they are traveled. Never empty.
    pub legs: Vec<Leg>,
}

impl Trip {
    /// A trip of the given legs, or `None` without any: a trip always has a
    /// leg.
    pub(crate) fn new(legs: Vec<Leg>) -> Option<Self> {
        (!legs.is_empty()).then_some(Self { legs })
    }

    /// Where and when the trip starts.
    ///
    /// # Panics
    ///
    /// If `legs` is empty, which it never is in a trip this crate parsed.
    #[must_use]
    #[expect(clippy::expect_used, reason = "no parsed trip is without legs")]
    pub fn departure(&self) -> &LegEnd {
        &self.legs.first().expect("a trip has a leg").departure
    }

    /// Where and when the trip ends.
    ///
    /// # Panics
    ///
    /// If `legs` is empty, which it never is in a trip this crate parsed.
    #[must_use]
    #[expect(clippy::expect_used, reason = "no parsed trip is without legs")]
    pub fn arrival(&self) -> &LegEnd {
        &self.legs.last().expect("a trip has a leg").arrival
    }

    /// A number that tells this trip from the others of an answer, and
    /// that stays the same when real-time data changes: from the planned
    /// times, the lines and the stops of its rides. The times of a walk
    /// follow the ride before it on some servers, so a walk counts only
    /// in a trip without a ride.
    fn identity(&self) -> u64 {
        // FNV-1a, since the hasher of the standard library may change
        // between two versions of Rust and a reference outlives neither.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mut add = |bytes: &[u8]| {
            for byte in bytes.iter().chain(&[0xff]) {
                hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
            }
        };
        let is_ride = |leg: &&Leg| matches!(leg.kind, LegKind::Transit { .. });
        let walks_only = !self.legs.iter().any(|leg| is_ride(&leg));
        for leg in self.legs.iter().filter(|leg| walks_only || is_ride(leg)) {
            add(&leg.departure.scheduled_time.unix_seconds.to_le_bytes());
            add(&leg.arrival.scheduled_time.unix_seconds.to_le_bytes());
            add(leg.departure.stop.id.as_bytes());
            if let LegKind::Transit { line, .. } = &leg.kind {
                add(line.name.as_bytes());
            }
        }
        hash
    }

    /// How often the traveler changes vehicles: the number of rides minus
    /// one, and zero for a trip without a ride. Walks are not rides, and a
    /// ride in the vehicle of the one before, see [`Leg::same_vehicle`],
    /// is no change.
    #[must_use]
    pub fn transfers(&self) -> usize {
        self.legs
            .iter()
            .filter(|leg| matches!(leg.kind, LegKind::Transit { .. }) && !leg.same_vehicle)
            .count()
            .saturating_sub(1)
    }

    /// How long the trip takes, in seconds: from the expected time of
    /// [`Trip::departure`] to the expected time of [`Trip::arrival`].
    ///
    /// # Panics
    ///
    /// If `legs` is empty, which it never is in a trip this crate parsed.
    #[must_use]
    pub fn duration_seconds(&self) -> i64 {
        let start = self.departure().expected_time().unix_seconds;
        self.arrival()
            .expected_time()
            .unix_seconds
            .saturating_sub(start)
    }
}

/// The run of one vehicle from its first stop to its last, as
/// [`Network::parse_journey`](crate::Network::parse_journey) returns it.
/// A [`Trip`] is a way from one place to another and can use several
/// runs, each for a part of it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Journey {
    /// The line the vehicle runs on.
    pub line: Line,
    /// Where the vehicle is headed, as shown on it.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub direction: Option<String>,
    /// Every call of the vehicle in the order of travel. The first has no
    /// arrival and the last no departure. The departure that named the
    /// run is among them, with the ID of its stop and its scheduled time.
    pub stops: Vec<Stopover>,
    /// Whether the whole run does not take place. A single stop that the
    /// vehicle skips is marked on that stop.
    pub cancelled: bool,
    /// What the server says about the run: disruptions and hints. Empty if
    /// it says nothing.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(default, deserialize_with = "crate::wasm::or_default")
    )]
    pub remarks: Vec<Remark>,
}

impl Journey {
    /// What a server's answer without a run stands for.
    pub(crate) fn unknown() -> crate::Error {
        crate::Error::NotFound {
            message: "the server does not know the run".to_owned(),
        }
    }
}

/// The text of a [`Departure::journey_id`] for protocols that name a run
/// by more than one value.
pub(crate) fn journey_id<T: serde::Serialize>(parts: &T) -> Option<String> {
    serde_json::to_string(parts).ok()
}

/// The values in an ID that [`journey_id`] made.
pub(crate) fn journey_parts<'a, T: serde::Deserialize<'a>>(id: &'a str) -> Result<T, crate::Error> {
    serde_json::from_str(id).map_err(|_| crate::Error::InvalidQuery {
        message: "the ID does not name a run on this network".to_owned(),
    })
}

/// One part of a [`Trip`]: a ride in one vehicle, or a walk.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Leg {
    /// How this part is traveled.
    pub kind: LegKind,
    /// Where and when the leg starts.
    pub departure: LegEnd,
    /// Where and when the leg ends.
    pub arrival: LegEnd,
    /// The stops the vehicle calls at between the two ends.
    pub intermediate_stops: Vec<Stopover>,
    /// Whether the ride does not take place, or does not call at the stop
    /// where the leg starts or ends.
    pub cancelled: bool,
    /// Whether the traveler stays in the vehicle of the ride before: the
    /// vehicle goes on under another line or another number of the run.
    /// [`Trip::transfers`] does not count such a ride. MOTIS joins both
    /// parts into one leg under the first line instead.
    pub same_vehicle: bool,
    /// What the server says about it: disruptions and hints. Empty if it
    /// says nothing.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(default, deserialize_with = "crate::wasm::or_default")
    )]
    pub remarks: Vec<Remark>,
    /// The way the leg takes, as a line of positions from its start to its
    /// end, to draw on a map. Empty if the server sends none.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(default, deserialize_with = "crate::wasm::or_default")
    )]
    pub path: Vec<Coordinate>,
    /// Names the run of the vehicle for
    /// [`Network::journey_request`](crate::Network::journey_request).
    /// `None` for a walk, and if the server does not name the run. The
    /// text is made for the network it came from and has no meaning
    /// elsewhere; a server knows a run for about a day.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub journey_id: Option<String>,
}

impl Leg {
    /// The line of the ride. `None` for a leg that is no ride.
    #[must_use]
    pub fn line(&self) -> Option<&Line> {
        match &self.kind {
            LegKind::Transit { line, .. } => Some(line),
            LegKind::Walk | LegKind::Other => None,
        }
    }
}

/// How a [`Leg`] is traveled.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(tag = "type", rename_all = "camelCase")
)]
pub enum LegKind {
    /// A ride in a public transport vehicle.
    Transit {
        /// The line the vehicle runs on.
        line: Line,
        /// Where the vehicle is headed, as shown on it.
        #[cfg_attr(
            feature = "unstable-wasm",
            serde(skip_serializing_if = "Option::is_none")
        )]
        direction: Option<String>,
    },
    /// A walk, including one inside a station to change vehicles.
    Walk,
    /// Any other way to travel, such as a bike or a taxi.
    Other,
}

/// The start or the end of a [`Leg`]. The fields follow the same rules as
/// those of a [`Departure`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct LegEnd {
    /// The stop, platform or other place.
    pub stop: Location,
    /// The time according to the timetable. For a walk it is the time the
    /// server planned the trip with. Most servers plan with real-time data,
    /// so a walk after a late ride starts when that ride arrives and has no
    /// predicted time of its own.
    pub scheduled_time: Timestamp,
    /// The predicted time. `None` if the server has no prediction. Few
    /// servers have one for a walk, see `scheduled_time`.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub realtime_time: Option<Timestamp>,
    /// The platform according to the timetable.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub scheduled_platform: Option<String>,
    /// The platform as far as the server knows now.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub realtime_platform: Option<String>,
    /// Whether the vehicle skips this stop although the timetable has it.
    pub cancelled: bool,
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
impl Stopover {
    /// The vehicle leaving this stop as an end of a leg, so that the
    /// helpers of a departure apply: the expected time, the local times
    /// and the delay. It has the stop, the platforms and the cancellation
    /// of the stopover. `None` if the stopover has no scheduled departure,
    /// as the last stop of a run.
    #[must_use]
    pub fn departure(&self) -> Option<LegEnd> {
        self.clone().into_leg_start()
    }

    /// The vehicle arriving at this stop as an end of a leg, as
    /// [`Stopover::departure`] gives the one leaving. `None` if the
    /// stopover has no scheduled arrival, as the first stop of a run.
    #[must_use]
    pub fn arrival(&self) -> Option<LegEnd> {
        self.clone().into_leg_end()
    }
}

impl Stopover {
    /// The platform to show: the one the server knows now if there is one,
    /// otherwise the one of the timetable.
    #[must_use]
    pub fn platform(&self) -> Option<&str> {
        self.realtime_platform
            .as_deref()
            .or(self.scheduled_platform.as_deref())
    }

    /// The stopover as the start of a leg, if it has a departure time.
    pub(crate) fn into_leg_start(self) -> Option<LegEnd> {
        Some(LegEnd {
            stop: self.stop,
            scheduled_time: self.scheduled_departure?,
            realtime_time: self.realtime_departure,
            scheduled_platform: self.scheduled_platform,
            realtime_platform: self.realtime_platform,
            cancelled: self.cancelled,
        })
    }

    /// The stopover as the vehicle leaving or arriving there, if it has
    /// the time of that side.
    pub(crate) fn on(self, board: Board) -> Option<LegEnd> {
        match board {
            Board::Departures => self.into_leg_start(),
            Board::Arrivals => self.into_leg_end(),
        }
    }

    /// The stopover as the end of a leg, if it has an arrival time.
    pub(crate) fn into_leg_end(self) -> Option<LegEnd> {
        Some(LegEnd {
            stop: self.stop,
            scheduled_time: self.scheduled_arrival?,
            realtime_time: self.realtime_arrival,
            scheduled_platform: self.scheduled_platform,
            realtime_platform: self.realtime_platform,
            cancelled: self.cancelled,
        })
    }
}

/// A call at a stop: where it is and when the vehicle arrives and leaves.
/// The fields follow the same rules as those of a [`Departure`].
/// [`Stopover::arrival`] and [`Stopover::departure`] give each side with
/// the helpers that a departure has.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "uniffi", uniffi::export(Debug))]
#[cfg_attr(
    feature = "unstable-wasm",
    derive(serde::Serialize, serde::Deserialize, tsify::Tsify),
    serde(rename_all = "camelCase")
)]
pub struct Stopover {
    /// The stop, platform or other place.
    pub stop: Location,
    /// The arrival time according to the timetable.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub scheduled_arrival: Option<Timestamp>,
    /// The predicted arrival time. `None` if the server has no prediction.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub realtime_arrival: Option<Timestamp>,
    /// The departure time according to the timetable.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub scheduled_departure: Option<Timestamp>,
    /// The predicted departure time. `None` if the server has no prediction.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub realtime_departure: Option<Timestamp>,
    /// The platform according to the timetable.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub scheduled_platform: Option<String>,
    /// The platform as far as the server knows now.
    #[cfg_attr(
        feature = "unstable-wasm",
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub realtime_platform: Option<String>,
    /// Whether the vehicle skips this stop although the timetable has it.
    pub cancelled: bool,
}

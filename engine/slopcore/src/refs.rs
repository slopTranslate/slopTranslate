//! Named references ("more like Linear", "kinda Blade Runner", "Wes Anderson style") and the language the user spoke.
//! Pure string work, shared by the prompt builder and the guard.

/// Well-known names people use as a look, feel or sound reference, in display form.
/// Lowercased speech is matched against these; a name counts only in a reference phrase
/// ("like X", "kinda X", "X style"), so "post it on TikTok" is not a reference.
const KNOWN: &[&str] = &[
    // products, brands, sites
    "Linear", "Stripe", "Apple", "Notion", "Vercel", "Raycast", "Figma", "Airbnb", "Spotify", "Superhuman", "Wispr Flow", "Framer",
    "Duolingo", "Headspace", "Revolut", "Monzo", "Mailchimp", "GitHub", "Google", "Tesla", "Nike", "IKEA", "Muji", "Teenage Engineering",
    "Braun", "Dieter Rams", "Obsidian", "Loom", "Webflow", "Shopify", "Gumroad", "Substack", "The Verge", "Bloomberg",
    "New York Times", "Wired", "Netflix", "Uber", "Robinhood", "Cash App", "Brex", "Plaid", "OpenAI", "Anthropic",
    "ChatGPT", "Perplexity", "Discord", "Slack", "WhatsApp", "Telegram", "Instagram", "TikTok", "Snapchat", "Pinterest", "Hacker News",
    "Craigslist", "Windows 95", "macOS", "iOS", "Vision Pro", "Porsche", "Rolex", "Aesop", "Glossier", "Patagonia", "Supreme", "Off-White",
    "Awwwards", "Dribbble", "Read.cv", "Cal.com", "Supabase", "Tailwind UI", "shadcn",
    // games
    "Celeste", "Hollow Knight", "Hades", "Dead Cells", "Cuphead", "Zelda", "Breath of the Wild", "Mario", "Super Mario", "Sonic",
    "Minecraft", "Fortnite", "Dark Souls", "Elden Ring", "Sekiro", "Doom", "Halo", "Overwatch", "Valorant", "Apex Legends", "Stardew Valley",
    "Animal Crossing", "Undertale", "Katamari", "Half-Life", "Monument Valley", "Hyper Light Drifter",
    "Devil May Cry", "Bayonetta", "God of War", "Street Fighter", "Smash Bros", "Rocket League", "Geometry Dash", "Flappy Bird",
    "Vampire Survivors", "Balatro", "Terraria", "Factorio", "Among Us", "Fall Guys", "Blox Fruits", "Adopt Me",
    "Tetris", "Pac-Man", "Katana Zero", "Hotline Miami", "Risk of Rain", "Slay the Spire", "Pokemon", "Persona 5", "Final Fantasy",
    "Genshin Impact", "GTA", "Red Dead", "The Last of Us", "Uncharted", "Tony Hawk", "Super Meat Boy", "Shovel Knight", "Death Stranding",
    // film, animation, art, photography
    "Blade Runner", "Ghibli", "Studio Ghibli", "Miyazaki", "Wes Anderson", "Pixar", "Disney", "DreamWorks", "Spider-Verse", "Arcane", "Akira",
    "Ghost in the Shell", "Cyberpunk 2077", "Tron", "The Matrix", "Star Wars", "Dune", "Interstellar", "Christopher Nolan", "Nolan", "Kubrick",
    "Tarantino", "Wong Kar-wai", "David Fincher", "Fincher", "A24", "Euphoria", "Stranger Things", "Mad Max", "John Wick", "Moebius",
    "Van Gogh", "Monet", "Hokusai", "Banksy", "Warhol", "Edward Hopper", "Kodak Portra", "National Geographic", "Vogue", "Kinfolk",
    "Roger Deakins", "Denis Villeneuve", "Villeneuve", "Ridley Scott", "Tim Burton", "Guillermo del Toro", "Makoto Shinkai",
    "Demon Slayer", "JoJo", "One Piece", "Attack on Titan", "The Simpsons", "Rick and Morty", "South Park", "Lego", "Sofia Coppola",
    "Twin Peaks", "David Lynch", "Spike Jonze", "Michel Gondry", "Annie Leibovitz", "Gregory Crewdson",
    // music
    "Daft Punk", "The Weeknd", "Billie Eilish", "Taylor Swift", "Drake", "Kendrick Lamar", "Travis Scott", "Frank Ocean",
    "Tame Impala", "Radiohead", "The Beatles", "Hans Zimmer", "John Williams", "Ludovico Einaudi", "Nujabes", "Lofi Girl",
    "Aphex Twin", "Deadmau5", "Skrillex", "Avicii", "Calvin Harris", "Kanye", "Beyonce", "Rihanna", "Lana Del Rey", "Arctic Monkeys",
    "Gorillaz", "Coldplay", "Imagine Dragons", "Metallica", "Nirvana", "Pink Floyd", "Joe Hisaishi", "Koji Kondo", "C418", "Toby Fox",
    "Lena Raine", "Kavinsky", "M83", "Odesza", "Fred again", "Bonobo", "Khruangbin", "Phoebe Bridgers", "Mitski", "The 1975",
    "Glass Animals", "Post Malone", "Bad Bunny", "Rosalia", "Stromae", "BTS", "Blackpink", "Boards of Canada", "Jamie xx",
    "Bon Iver", "Mac DeMarco", "Clairo", "Childish Gambino", "Tyler, the Creator", "Mitch Murder", "Carpenter Brut", "Perturbator",
];

/// Words that lead into a reference: "like X", "kinda X", "more like X", "similar to X", "in the style of X".
const BEFORE: &[&str] = &["like", "kinda", "sorta", "similar", "inspired", "style", "of", "à", "a la", "think", "way", "vibe", "vibes", "than"];
/// Words that follow a reference: "X style", "X vibes", "X-esque".
const AFTER: &[&str] = &["style", "styled", "vibe", "vibes", "aesthetic", "look", "feel", "esque", "like", "inspired", "energy", "type", "ad", "ads", "level", "does", "did"];
/// Skipped between the lead word and the name: "like the", "kinda like a".
const SKIP: &[&str] = &["the", "um", "uh", "more", "a", "an", "just", "really", "super", "kind", "sort", "of", "to", "by", "same", "as", "like", "kinda"];
/// Capitalized words that are never a name on their own.
const NOT_NAMES: &[&str] = &["I", "I'm", "It", "The", "A", "An", "And", "But", "So", "Make", "Like", "Just", "Um", "Uh", "Ok", "Okay", "This", "That", "My", "Me"];

fn tokens(s: &str) -> Vec<String> {
    s.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '’' || c == '-' || c == '.'))
        .map(|w| {
            let w = w.trim_matches(|c: char| c == '.' || c == '-' || c == '\'' || c == '’');
            let w = w.strip_suffix("'s").or_else(|| w.strip_suffix("’s")).unwrap_or(w);
            w.to_string()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

fn lc(v: &[String]) -> Vec<String> {
    v.iter().map(|w| w.to_lowercase()).collect()
}

/// True when the word just before index `i` (skipping filler) leads into a reference, or the word after `end` follows one.
fn in_reference_phrase(low: &[String], i: usize, end: usize) -> bool {
    let mut j = i;
    while j > 0 {
        j -= 1;
        let w = low[j].as_str();
        if BEFORE.contains(&w) {
            return true;
        }
        if !SKIP.contains(&w) || i - j > 4 {
            break;
        }
    }
    low.get(end).map(|w| AFTER.contains(&w.as_str()) || w.ends_with("esque")).unwrap_or(false)
        || low.get(i).map(|w| w.ends_with("-style") || w.ends_with("-like") || w.ends_with("-esque")).unwrap_or(false)
}

/// Named references in what was said, in display form ("Linear", "Wispr Flow", "Blade Runner"), first mention order.
pub fn named_references(said: &str) -> Vec<String> {
    let toks = tokens(said);
    let low = lc(&toks);
    let mut out: Vec<(usize, String)> = Vec::new();
    let mut used = vec![false; toks.len()];
    // Known names, longest first so "Studio Ghibli" wins over "Ghibli".
    let mut known: Vec<(&str, Vec<String>)> = KNOWN.iter().map(|k| (*k, lc(&tokens(k)))).collect();
    known.sort_by_key(|(_, t)| std::cmp::Reverse(t.len()));
    for (name, kt) in &known {
        if kt.is_empty() || kt.len() > low.len() {
            continue;
        }
        for i in 0..=low.len() - kt.len() {
            let mut hit = (0..kt.len()).all(|k| low[i + k] == kt[k]);
            // "hollow-knight-style": a single hyphenated token holding the whole name
            if !hit && kt.len() == 1 {
                if let Some(base) = low[i].strip_suffix("-style").or_else(|| low[i].strip_suffix("-like")).or_else(|| low[i].strip_suffix("-esque")) {
                    hit = base == kt[0];
                }
            }
            if hit && !used[i..i + kt.len()].iter().any(|u| *u) && in_reference_phrase(&low, i, i + kt.len()) {
                used[i..i + kt.len()].iter_mut().for_each(|u| *u = true);
                if !out.iter().any(|(_, n)| n == name) {
                    out.push((i, name.to_string()));
                }
            }
        }
    }
    // Unknown names the transcript capitalized: "like Wispr Flow", "like Granola".
    let mut i = 1;
    while i < toks.len() {
        let cap = |w: &String| w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && !NOT_NAMES.contains(&w.as_str());
        let mut e = i;
        while e < toks.len() && e - i < 3 && cap(&toks[e]) && !used[e] {
            e += 1;
        }
        if e > i && in_reference_phrase(&low, i, e) {
            let name = toks[i..e].join(" ");
            if !out.iter().any(|(_, n)| n.eq_ignore_ascii_case(&name)) {
                out.push((i, name));
            }
            i = e;
        } else {
            i += 1;
        }
    }
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, n)| n).collect()
}

/// Does `text` mention the reference (case-insensitive, ignoring hyphens and spaces)?
pub fn mentions(text: &str, name: &str) -> bool {
    let norm = |s: &str| s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    norm(text).contains(&norm(name))
}

const LANGS: &[(&str, &[&str], &[&str])] = &[
    // (English name, its own names, marker words)
    ("Spanish", &["spanish", "español", "espanol", "castellano"], &[
        "escríbeme", "escribe", "escribir", "redacta", "hazme", "para", "que", "una", "un", "el", "la", "los", "las", "de", "del", "mi", "quiero",
        "con", "por", "suene", "correo", "mensaje", "corto", "corta", "le", "lo", "es", "y", "conocí", "semana", "pasada", "enseñarle", "cliente",
    ]),
    ("German", &["german", "deutsch"], &[
        "schreib", "schreibe", "mir", "eine", "einen", "einem", "ich", "und", "nicht", "zu", "für", "mit", "ist", "das", "die", "der", "ihnen",
        "kurze", "kurz", "möglichen", "kunden", "will", "zeigen", "aufdringlich", "bitte", "nachricht", "antwort", "wir", "unser", "meine",
    ]),
    ("French", &["french", "français", "francais"], &[
        "écris", "écrivez", "écrire", "rédige", "une", "un", "pour", "je", "veux", "qui", "est", "sans", "à", "mon", "ma", "mes", "le", "la",
        "les", "des", "réponse", "client", "parce", "sa", "commande", "retard", "semaines", "m'excuser", "promettre", "et", "pas", "avec",
    ]),
    ("Uzbek", &["uzbek", "o'zbek", "o‘zbek", "ozbek"], &[
        "yoz", "yozib", "yozing", "ber", "bering", "menga", "uchun", "va", "bilan", "kerak", "xat", "haqida", "qisqa", "bir", "men", "mening",
        "ilovam", "post", "xabar", "investorga", "mijozga", "emas", "juda", "qil", "qiling",
    ]),
];

const ENGLISH: &[&str] = &[
    "the", "and", "to", "a", "is", "it", "for", "my", "me", "with", "that", "this", "make", "like", "i", "you", "of", "in", "on", "so", "but",
    "write", "an", "can", "just", "kinda", "want", "be", "not",
];

/// The language the user spoke, when it is clearly not English: "Spanish", "German", "Russian", "French", "Uzbek", "Ukrainian".
pub fn spoken_language(said: &str) -> Option<&'static str> {
    let letters: Vec<char> = said.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.is_empty() {
        return None;
    }
    let cyr = letters.iter().filter(|c| ('\u{0400}'..='\u{04FF}').contains(*c)).count();
    if cyr * 2 > letters.len() {
        if said.chars().any(|c| matches!(c, 'ў' | 'қ' | 'ғ' | 'ҳ' | 'Ў' | 'Қ' | 'Ғ' | 'Ҳ')) {
            return Some("Uzbek");
        }
        if said.chars().any(|c| matches!(c, 'і' | 'ї' | 'є' | 'ґ' | 'І' | 'Ї' | 'Є')) {
            return Some("Ukrainian");
        }
        return Some("Russian");
    }
    let low = said.to_lowercase();
    let words: Vec<&str> = low.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '‘')).filter(|w| !w.is_empty()).collect();
    let en = words.iter().filter(|w| ENGLISH.contains(w)).count();
    let mut best: Option<(&'static str, usize)> = None;
    for (name, _, marks) in LANGS {
        let n = words.iter().filter(|w| marks.contains(w)).count();
        if n >= 3 && n > en * 2 && best.map(|(_, b)| n > b).unwrap_or(true) {
            best = Some((name, n));
        }
    }
    best.map(|(n, _)| n)
}

/// Every name the language goes by (English first), for the guard.
pub fn language_names(lang: &str) -> Vec<&'static str> {
    match lang {
        "Russian" => vec!["russian", "русск"],
        "Ukrainian" => vec!["ukrainian", "українськ"],
        _ => LANGS.iter().find(|(n, _, _)| *n == lang).map(|(_, own, _)| own.to_vec()).unwrap_or_default(),
    }
}

/// Words that say the output is text a person will read (any of the supported languages).
const TEXT_WORDS: &[&str] = &[
    "email", "e-mail", "mail", "message", "post", "tweet", "reply", "letter", "linkedin", "caption", "bio", "newsletter", "note", "dm",
    "correo", "mensaje", "carta", "respuesta", "publicación", "nachricht", "antwort", "brief", "beitrag", "courriel", "réponse", "lettre",
    "publication", "письмо", "сообщение", "пост", "ответ", "текст", "твит", "xat", "xabar", "javob", "matn", "telegram", "телеграм",
];

/// The user spoke another language and wants text a person will read: the prompt must ask for that language.
pub fn text_language(said: &str) -> Option<&'static str> {
    let lang = spoken_language(said)?;
    let low = said.to_lowercase();
    TEXT_WORDS.iter().any(|w| low.split(|c: char| !c.is_alphanumeric() && c != '-').any(|t| t == *w || (t.len() > 4 && t.starts_with(*w) && w.chars().count() >= 4))).then_some(lang)
}

use crate::config::CalcMethod;

#[derive(Clone, Copy, Debug)]
pub struct City {
    pub name_en: &'static str,
    pub name_ar: &'static str,
    pub country_en: &'static str,
    pub country_ar: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub tz: &'static str,
    pub default_method: CalcMethod,
}

pub const CITIES: &[City] = &[
    // Egypt
    City { name_en: "Cairo", name_ar: "القاهرة", country_en: "Egypt", country_ar: "مصر", lat: 30.0444, lon: 31.2357, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Alexandria", name_ar: "الإسكندرية", country_en: "Egypt", country_ar: "مصر", lat: 31.2001, lon: 29.9187, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Giza", name_ar: "الجيزة", country_en: "Egypt", country_ar: "مصر", lat: 30.0131, lon: 31.2089, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Mansoura", name_ar: "المنصورة", country_en: "Egypt", country_ar: "مصر", lat: 31.0409, lon: 31.3785, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Tanta", name_ar: "طنطا", country_en: "Egypt", country_ar: "مصر", lat: 30.7865, lon: 31.0004, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Port Said", name_ar: "بورسعيد", country_en: "Egypt", country_ar: "مصر", lat: 31.2653, lon: 32.3019, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Suez", name_ar: "السويس", country_en: "Egypt", country_ar: "مصر", lat: 29.9668, lon: 32.5498, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Ismailia", name_ar: "الإسماعيلية", country_en: "Egypt", country_ar: "مصر", lat: 30.5965, lon: 32.2715, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Asyut", name_ar: "أسيوط", country_en: "Egypt", country_ar: "مصر", lat: 27.1809, lon: 31.1837, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Fayoum", name_ar: "الفيوم", country_en: "Egypt", country_ar: "مصر", lat: 29.3084, lon: 30.8428, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Luxor", name_ar: "الأقصر", country_en: "Egypt", country_ar: "مصر", lat: 25.6872, lon: 32.6396, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Aswan", name_ar: "أسوان", country_en: "Egypt", country_ar: "مصر", lat: 24.0889, lon: 32.8998, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Hurghada", name_ar: "الغردقة", country_en: "Egypt", country_ar: "مصر", lat: 27.2579, lon: 33.8116, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    City { name_en: "Sharm El-Sheikh", name_ar: "شرم الشيخ", country_en: "Egypt", country_ar: "مصر", lat: 27.9158, lon: 34.3300, tz: "Africa/Cairo", default_method: CalcMethod::Egyptian },
    // Arabian Peninsula & MENA
    City { name_en: "Makkah", name_ar: "مكة المكرمة", country_en: "Saudi Arabia", country_ar: "السعودية", lat: 21.4225, lon: 39.8262, tz: "Asia/Riyadh", default_method: CalcMethod::UmmAlQura },
    City { name_en: "Madinah", name_ar: "المدينة المنورة", country_en: "Saudi Arabia", country_ar: "السعودية", lat: 24.4672, lon: 39.6112, tz: "Asia/Riyadh", default_method: CalcMethod::UmmAlQura },
    City { name_en: "Riyadh", name_ar: "الرياض", country_en: "Saudi Arabia", country_ar: "السعودية", lat: 24.7136, lon: 46.6753, tz: "Asia/Riyadh", default_method: CalcMethod::UmmAlQura },
    City { name_en: "Jeddah", name_ar: "جدة", country_en: "Saudi Arabia", country_ar: "السعودية", lat: 21.4858, lon: 39.1925, tz: "Asia/Riyadh", default_method: CalcMethod::UmmAlQura },
    City { name_en: "Dammam", name_ar: "الدمام", country_en: "Saudi Arabia", country_ar: "السعودية", lat: 26.4207, lon: 50.0888, tz: "Asia/Riyadh", default_method: CalcMethod::UmmAlQura },
    City { name_en: "Dubai", name_ar: "دبي", country_en: "United Arab Emirates", country_ar: "الإمارات", lat: 25.2048, lon: 55.2708, tz: "Asia/Dubai", default_method: CalcMethod::Dubai },
    City { name_en: "Abu Dhabi", name_ar: "أبوظبي", country_en: "United Arab Emirates", country_ar: "الإمارات", lat: 24.4539, lon: 54.3773, tz: "Asia/Dubai", default_method: CalcMethod::Dubai },
    City { name_en: "Doha", name_ar: "الدوحة", country_en: "Qatar", country_ar: "قطر", lat: 25.2854, lon: 51.5310, tz: "Asia/Qatar", default_method: CalcMethod::Qatar },
    City { name_en: "Kuwait City", name_ar: "الكويت", country_en: "Kuwait", country_ar: "الكويت", lat: 29.3759, lon: 47.9774, tz: "Asia/Kuwait", default_method: CalcMethod::Kuwait },
    City { name_en: "Manama", name_ar: "المنامة", country_en: "Bahrain", country_ar: "البحرين", lat: 26.2285, lon: 50.5860, tz: "Asia/Bahrain", default_method: CalcMethod::UmmAlQura },
    City { name_en: "Muscat", name_ar: "مسقط", country_en: "Oman", country_ar: "عمان", lat: 23.5880, lon: 58.3829, tz: "Asia/Muscat", default_method: CalcMethod::UmmAlQura },
    City { name_en: "Amman", name_ar: "عمان", country_en: "Jordan", country_ar: "الأردن", lat: 31.9539, lon: 35.9106, tz: "Asia/Amman", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Jerusalem", name_ar: "القدس", country_en: "Palestine", country_ar: "فلسطين", lat: 31.7683, lon: 35.2137, tz: "Asia/Jerusalem", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Beirut", name_ar: "بيروت", country_en: "Lebanon", country_ar: "لبنان", lat: 33.8938, lon: 35.5018, tz: "Asia/Beirut", default_method: CalcMethod::Egyptian },
    City { name_en: "Damascus", name_ar: "دمشق", country_en: "Syria", country_ar: "سوريا", lat: 33.5138, lon: 36.2765, tz: "Asia/Damascus", default_method: CalcMethod::Egyptian },
    City { name_en: "Baghdad", name_ar: "بغداد", country_en: "Iraq", country_ar: "العراق", lat: 33.3152, lon: 44.3661, tz: "Asia/Baghdad", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Sanaa", name_ar: "صنعاء", country_en: "Yemen", country_ar: "اليمن", lat: 15.3694, lon: 44.1910, tz: "Asia/Aden", default_method: CalcMethod::UmmAlQura },
    City { name_en: "Khartoum", name_ar: "الخرطوم", country_en: "Sudan", country_ar: "السودان", lat: 15.5007, lon: 32.5599, tz: "Africa/Khartoum", default_method: CalcMethod::Egyptian },
    City { name_en: "Tripoli", name_ar: "طرابلس", country_en: "Libya", country_ar: "ليبيا", lat: 32.8872, lon: 13.1913, tz: "Africa/Tripoli", default_method: CalcMethod::Egyptian },
    City { name_en: "Tunis", name_ar: "تونس", country_en: "Tunisia", country_ar: "تونس", lat: 36.8065, lon: 10.1815, tz: "Africa/Tunis", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Algiers", name_ar: "الجزائر", country_en: "Algeria", country_ar: "الجزائر", lat: 36.7538, lon: 3.0588, tz: "Africa/Algiers", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Rabat", name_ar: "الرباط", country_en: "Morocco", country_ar: "المغرب", lat: 34.0209, lon: -6.8416, tz: "Africa/Casablanca", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Casablanca", name_ar: "الدار البيضاء", country_en: "Morocco", country_ar: "المغرب", lat: 33.5731, lon: -7.5898, tz: "Africa/Casablanca", default_method: CalcMethod::MuslimWorldLeague },
    // Turkey & Europe
    City { name_en: "Istanbul", name_ar: "إسطنبول", country_en: "Turkey", country_ar: "تركيا", lat: 41.0082, lon: 28.9784, tz: "Europe/Istanbul", default_method: CalcMethod::Turkey },
    City { name_en: "Ankara", name_ar: "أنقرة", country_en: "Turkey", country_ar: "تركيا", lat: 39.9334, lon: 32.8597, tz: "Europe/Istanbul", default_method: CalcMethod::Turkey },
    City { name_en: "London", name_ar: "لندن", country_en: "United Kingdom", country_ar: "المملكة المتحدة", lat: 51.5072, lon: -0.1276, tz: "Europe/London", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Birmingham", name_ar: "برمنغهام", country_en: "United Kingdom", country_ar: "المملكة المتحدة", lat: 52.4862, lon: -1.8904, tz: "Europe/London", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Paris", name_ar: "باريس", country_en: "France", country_ar: "فرنسا", lat: 48.8566, lon: 2.3522, tz: "Europe/Paris", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Berlin", name_ar: "برلين", country_en: "Germany", country_ar: "ألمانيا", lat: 52.5200, lon: 13.4050, tz: "Europe/Berlin", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Amsterdam", name_ar: "أمستردام", country_en: "Netherlands", country_ar: "هولندا", lat: 52.3676, lon: 4.9041, tz: "Europe/Amsterdam", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Brussels", name_ar: "بروكسل", country_en: "Belgium", country_ar: "بلجيكا", lat: 50.8503, lon: 4.3517, tz: "Europe/Brussels", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Madrid", name_ar: "مدريد", country_en: "Spain", country_ar: "إسبانيا", lat: 40.4168, lon: -3.7038, tz: "Europe/Madrid", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Rome", name_ar: "روما", country_en: "Italy", country_ar: "إيطاليا", lat: 41.9028, lon: 12.4964, tz: "Europe/Rome", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Stockholm", name_ar: "ستوكهولم", country_en: "Sweden", country_ar: "السويد", lat: 59.3293, lon: 18.0686, tz: "Europe/Stockholm", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Oslo", name_ar: "أوسلو", country_en: "Norway", country_ar: "النرويج", lat: 59.9139, lon: 10.7522, tz: "Europe/Oslo", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Tromsø", name_ar: "ترومسو", country_en: "Norway", country_ar: "النرويج", lat: 69.6492, lon: 18.9553, tz: "Europe/Oslo", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Moscow", name_ar: "موسكو", country_en: "Russia", country_ar: "روسيا", lat: 55.7558, lon: 37.6173, tz: "Europe/Moscow", default_method: CalcMethod::MuslimWorldLeague },
    // Americas
    City { name_en: "New York", name_ar: "نيويورك", country_en: "United States", country_ar: "الولايات المتحدة", lat: 40.7128, lon: -74.0060, tz: "America/New_York", default_method: CalcMethod::NorthAmerica },
    City { name_en: "Chicago", name_ar: "شيكاغو", country_en: "United States", country_ar: "الولايات المتحدة", lat: 41.8781, lon: -87.6298, tz: "America/Chicago", default_method: CalcMethod::NorthAmerica },
    City { name_en: "Los Angeles", name_ar: "لوس أنجلوس", country_en: "United States", country_ar: "الولايات المتحدة", lat: 34.0522, lon: -118.2437, tz: "America/Los_Angeles", default_method: CalcMethod::NorthAmerica },
    City { name_en: "Houston", name_ar: "هيوستن", country_en: "United States", country_ar: "الولايات المتحدة", lat: 29.7604, lon: -95.3698, tz: "America/Chicago", default_method: CalcMethod::NorthAmerica },
    City { name_en: "Dearborn", name_ar: "ديربورن", country_en: "United States", country_ar: "الولايات المتحدة", lat: 42.3223, lon: -83.1763, tz: "America/Detroit", default_method: CalcMethod::NorthAmerica },
    City { name_en: "Toronto", name_ar: "تورونتو", country_en: "Canada", country_ar: "كندا", lat: 43.6532, lon: -79.3832, tz: "America/Toronto", default_method: CalcMethod::NorthAmerica },
    City { name_en: "Montreal", name_ar: "مونتريال", country_en: "Canada", country_ar: "كندا", lat: 45.5017, lon: -73.5673, tz: "America/Toronto", default_method: CalcMethod::NorthAmerica },
    // Asia, Oceania & Africa
    City { name_en: "Jakarta", name_ar: "جاكرتا", country_en: "Indonesia", country_ar: "إندونيسيا", lat: -6.2088, lon: 106.8456, tz: "Asia/Jakarta", default_method: CalcMethod::Singapore },
    City { name_en: "Kuala Lumpur", name_ar: "كوالالمبور", country_en: "Malaysia", country_ar: "ماليزيا", lat: 3.1390, lon: 101.6869, tz: "Asia/Kuala_Lumpur", default_method: CalcMethod::Singapore },
    City { name_en: "Singapore", name_ar: "سنغافورة", country_en: "Singapore", country_ar: "سنغافورة", lat: 1.3521, lon: 103.8198, tz: "Asia/Singapore", default_method: CalcMethod::Singapore },
    City { name_en: "Karachi", name_ar: "كراتشي", country_en: "Pakistan", country_ar: "باكستان", lat: 24.8607, lon: 67.0011, tz: "Asia/Karachi", default_method: CalcMethod::Karachi },
    City { name_en: "Lahore", name_ar: "لاهور", country_en: "Pakistan", country_ar: "باكستان", lat: 31.5204, lon: 74.3587, tz: "Asia/Karachi", default_method: CalcMethod::Karachi },
    City { name_en: "Islamabad", name_ar: "إسلام آباد", country_en: "Pakistan", country_ar: "باكستان", lat: 33.6844, lon: 73.0479, tz: "Asia/Karachi", default_method: CalcMethod::Karachi },
    City { name_en: "Dhaka", name_ar: "دكا", country_en: "Bangladesh", country_ar: "بنغلاديش", lat: 23.8103, lon: 90.4125, tz: "Asia/Dhaka", default_method: CalcMethod::Karachi },
    City { name_en: "Delhi", name_ar: "دلهي", country_en: "India", country_ar: "الهند", lat: 28.7041, lon: 77.1025, tz: "Asia/Kolkata", default_method: CalcMethod::Karachi },
    City { name_en: "Mumbai", name_ar: "مومباي", country_en: "India", country_ar: "الهند", lat: 19.0760, lon: 72.8777, tz: "Asia/Kolkata", default_method: CalcMethod::Karachi },
    City { name_en: "Tehran", name_ar: "طهران", country_en: "Iran", country_ar: "إيران", lat: 35.6892, lon: 51.3890, tz: "Asia/Tehran", default_method: CalcMethod::Tehran },
    City { name_en: "Sydney", name_ar: "سيدني", country_en: "Australia", country_ar: "أستراليا", lat: -33.8688, lon: 151.2093, tz: "Australia/Sydney", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Melbourne", name_ar: "ملبورن", country_en: "Australia", country_ar: "أستراليا", lat: -37.8136, lon: 144.9631, tz: "Australia/Melbourne", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Tokyo", name_ar: "طوكيو", country_en: "Japan", country_ar: "اليابان", lat: 35.6762, lon: 139.6503, tz: "Asia/Tokyo", default_method: CalcMethod::MuslimWorldLeague },
    City { name_en: "Cape Town", name_ar: "كيب تاون", country_en: "South Africa", country_ar: "جنوب أفريقيا", lat: -33.9249, lon: 18.4241, tz: "Africa/Johannesburg", default_method: CalcMethod::MuslimWorldLeague },
];

/// Normalizes English/Latin and Arabic text for forgiving offline city search.
/// Strips Arabic tashkeel/tatweel and unifies alef/taa-marbuta/yaa variants.
pub fn normalize_search_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = true;
    for ch in input.chars().flat_map(char::to_lowercase) {
        if matches!(ch, '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}') {
            continue;
        }
        let mapped = match ch {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ة' => 'ه',
            'ى' | 'ئ' => 'ي',
            'ؤ' => 'و',
            'ø' | 'ö' | 'ó' | 'ò' | 'ô' | 'õ' => 'o',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'ü' | 'ú' | 'ù' | 'û' => 'u',
            'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
            'ş' => 's',
            'ç' => 'c',
            'ğ' => 'g',
            'ı' | 'í' | 'ì' | 'î' | 'ï' => 'i',
            c if c.is_whitespace() => {
                if !prev_space {
                    out.push(' ');
                    prev_space = true;
                }
                continue;
            }
            other => other,
        };
        out.push(mapped);
        prev_space = false;
    }
    out.trim().to_string()
}

/// Searches the offline city dataset across both English and Arabic names and countries.
pub fn search_cities(query: &str, limit: usize) -> Vec<&'static City> {
    if limit == 0 {
        return Vec::new();
    }
    let q = normalize_search_text(query);
    if q.is_empty() {
        return CITIES.iter().take(limit).collect();
    }
    let mut scored: Vec<(u8, usize, &'static City)> = Vec::new();
    for (idx, city) in CITIES.iter().enumerate() {
        let name_en = normalize_search_text(city.name_en);
        let name_ar = normalize_search_text(city.name_ar);
        let score = if name_en == q || name_ar == q {
            0
        } else if name_en.starts_with(&q) || name_ar.starts_with(&q) {
            1
        } else if name_en.contains(&q) || name_ar.contains(&q) {
            2
        } else {
            let country_en = normalize_search_text(city.country_en);
            let country_ar = normalize_search_text(city.country_ar);
            if country_en.contains(&q) || country_ar.contains(&q) {
                3
            } else {
                continue;
            }
        };
        scored.push((score, idx, city));
    }
    scored.sort_by_key(|(score, idx, _)| (*score, *idx));
    scored.into_iter().take(limit).map(|(_, _, city)| city).collect()
}

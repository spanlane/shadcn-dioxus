use std::borrow::Cow;

use dioxus::prelude::*;
use monoxus::foundation::date_time::{CalendarDateOrder, CalendarLabels};
use shadcn_dioxus::{
    CalendarCaptionLayout, CalendarDate, CalendarLocale, DateRange, RangeCalendar, Weekday,
};

use crate::components::language_selector::{Language, use_current_language};

fn arabic_locale() -> CalendarLocale {
    CalendarLocale::Custom(CalendarLabels {
        week_starts_on: Weekday::Sunday,
        date_order: CalendarDateOrder::MonthFirst,
        months_long: [
            Cow::Borrowed("يناير"),
            Cow::Borrowed("فبراير"),
            Cow::Borrowed("مارس"),
            Cow::Borrowed("أبريل"),
            Cow::Borrowed("مايو"),
            Cow::Borrowed("يونيو"),
            Cow::Borrowed("يوليو"),
            Cow::Borrowed("أغسطس"),
            Cow::Borrowed("سبتمبر"),
            Cow::Borrowed("أكتوبر"),
            Cow::Borrowed("نوفمبر"),
            Cow::Borrowed("ديسمبر"),
        ],
        months_short: [
            Cow::Borrowed("ينا"),
            Cow::Borrowed("فبر"),
            Cow::Borrowed("مار"),
            Cow::Borrowed("أبر"),
            Cow::Borrowed("ماي"),
            Cow::Borrowed("يون"),
            Cow::Borrowed("يول"),
            Cow::Borrowed("أغس"),
            Cow::Borrowed("سبت"),
            Cow::Borrowed("أكت"),
            Cow::Borrowed("نوف"),
            Cow::Borrowed("ديس"),
        ],
        months_narrow: [
            Cow::Borrowed("ي"),
            Cow::Borrowed("ف"),
            Cow::Borrowed("م"),
            Cow::Borrowed("أ"),
            Cow::Borrowed("و"),
            Cow::Borrowed("ن"),
            Cow::Borrowed("ل"),
            Cow::Borrowed("غ"),
            Cow::Borrowed("س"),
            Cow::Borrowed("ك"),
            Cow::Borrowed("ب"),
            Cow::Borrowed("د"),
        ],
        weekdays_long: [
            Cow::Borrowed("الأحد"),
            Cow::Borrowed("الاثنين"),
            Cow::Borrowed("الثلاثاء"),
            Cow::Borrowed("الأربعاء"),
            Cow::Borrowed("الخميس"),
            Cow::Borrowed("الجمعة"),
            Cow::Borrowed("السبت"),
        ],
        weekdays_short: [
            Cow::Borrowed("أحد"),
            Cow::Borrowed("إثن"),
            Cow::Borrowed("ثلا"),
            Cow::Borrowed("أرب"),
            Cow::Borrowed("خمي"),
            Cow::Borrowed("جمع"),
            Cow::Borrowed("سبت"),
        ],
        weekdays_narrow: [
            Cow::Borrowed("ح"),
            Cow::Borrowed("ن"),
            Cow::Borrowed("ث"),
            Cow::Borrowed("ر"),
            Cow::Borrowed("خ"),
            Cow::Borrowed("ج"),
            Cow::Borrowed("س"),
        ],
        year_suffix: Cow::Borrowed(""),
        day_suffix: Cow::Borrowed(""),
        selected_prefix: Cow::Borrowed("التاريخ المحدد:"),
        range_prefix: Cow::Borrowed("النطاق المحدد:"),
        range_separator: Cow::Borrowed("إلى"),
        empty_announcement: Cow::Borrowed("لم يتم تحديد تاريخ"),
    })
}

fn hebrew_locale() -> CalendarLocale {
    CalendarLocale::Custom(CalendarLabels {
        week_starts_on: Weekday::Sunday,
        date_order: CalendarDateOrder::MonthFirst,
        months_long: [
            Cow::Borrowed("ינואר"),
            Cow::Borrowed("פברואר"),
            Cow::Borrowed("מרץ"),
            Cow::Borrowed("אפריל"),
            Cow::Borrowed("מאי"),
            Cow::Borrowed("יוני"),
            Cow::Borrowed("יולי"),
            Cow::Borrowed("אוגוסט"),
            Cow::Borrowed("ספטמבר"),
            Cow::Borrowed("אוקטובר"),
            Cow::Borrowed("נובמבר"),
            Cow::Borrowed("דצמבר"),
        ],
        months_short: [
            Cow::Borrowed("ינו׳"),
            Cow::Borrowed("פבר׳"),
            Cow::Borrowed("מרץ"),
            Cow::Borrowed("אפר׳"),
            Cow::Borrowed("מאי"),
            Cow::Borrowed("יוני"),
            Cow::Borrowed("יולי"),
            Cow::Borrowed("אוג׳"),
            Cow::Borrowed("ספט׳"),
            Cow::Borrowed("אוק׳"),
            Cow::Borrowed("נוב׳"),
            Cow::Borrowed("דצמ׳"),
        ],
        months_narrow: [
            Cow::Borrowed("1"),
            Cow::Borrowed("2"),
            Cow::Borrowed("3"),
            Cow::Borrowed("4"),
            Cow::Borrowed("5"),
            Cow::Borrowed("6"),
            Cow::Borrowed("7"),
            Cow::Borrowed("8"),
            Cow::Borrowed("9"),
            Cow::Borrowed("10"),
            Cow::Borrowed("11"),
            Cow::Borrowed("12"),
        ],
        weekdays_long: [
            Cow::Borrowed("ראשון"),
            Cow::Borrowed("שני"),
            Cow::Borrowed("שלישי"),
            Cow::Borrowed("רביעי"),
            Cow::Borrowed("חמישי"),
            Cow::Borrowed("שישי"),
            Cow::Borrowed("שבת"),
        ],
        weekdays_short: [
            Cow::Borrowed("א׳"),
            Cow::Borrowed("ב׳"),
            Cow::Borrowed("ג׳"),
            Cow::Borrowed("ד׳"),
            Cow::Borrowed("ה׳"),
            Cow::Borrowed("ו׳"),
            Cow::Borrowed("ש׳"),
        ],
        weekdays_narrow: [
            Cow::Borrowed("א"),
            Cow::Borrowed("ב"),
            Cow::Borrowed("ג"),
            Cow::Borrowed("ד"),
            Cow::Borrowed("ה"),
            Cow::Borrowed("ו"),
            Cow::Borrowed("ש"),
        ],
        year_suffix: Cow::Borrowed(""),
        day_suffix: Cow::Borrowed(""),
        selected_prefix: Cow::Borrowed("תאריך נבחר:"),
        range_prefix: Cow::Borrowed("טווח נבחר:"),
        range_separator: Cow::Borrowed("עד"),
        empty_announcement: Cow::Borrowed("לא נבחר תאריך"),
    })
}

#[component]
pub fn RangeCalendarRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 12),
            CalendarDate::new(2026, 4, 18),
        )
    });

    let locale = match lang {
        Language::En => CalendarLocale::EnUs,
        Language::Ar => arabic_locale(),
        Language::He => hebrew_locale(),
    };

    rsx! {
        RangeCalendar::Root {
            today: Some(today),
            default_placeholder: Some(today),
            value: Some(range()),
            on_value_change: move |next: DateRange| range.set(next),
            caption_layout: CalendarCaptionLayout::Dropdown,
            dir: Some(lang.dir()),
            locale: Some(locale),
            class: "rounded-lg border [--cell-size:--spacing(9)]",
        }
    }
}

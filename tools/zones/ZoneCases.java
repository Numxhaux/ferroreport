import java.text.*;
import java.util.*;

/** Prints what Java 21 writes for dates in several time zones and locales, for
 *  crates/ferroreport/tests/time_zones.tsv:
 *  I TAB zone TAB tag TAB millis TAB wall time TAB one column per pattern of PATTERNS (an instant);
 *  L TAB zone TAB wall time read in the zone TAB what en_US writes of it with LOCAL (a clock time). */
public class ZoneCases {
    static final String[] ZONES = {"America/Santo_Domingo", "America/New_York", "America/Los_Angeles", "America/St_Johns",
        "America/Sao_Paulo", "America/Mexico_City", "Europe/Madrid", "Europe/London", "Europe/Dublin", "Asia/Kolkata",
        "Asia/Kathmandu", "Asia/Tokyo", "Australia/Adelaide", "Australia/Lord_Howe", "Pacific/Chatham", "GMT", "Etc/GMT+4",
        "PST", "EST", "GMT-04:00", "GMT+5:30"};
    static final String[] TAGS = {"en_US", "en_GB", "en_AU", "en_CA", "es_DO", "es", "es_MX", "es_US", "fr_FR", "fr_CA",
        "pt_BR", "pt_PT", "de_DE", "de_CH", "it_IT", "ja_JP"};
    static final String[] PATTERNS = {"yyyy-MM-dd HH:mm:ss z", "zzzz", "Z", "X", "XX", "XXX", "full", "long", "hide,long"};
    static final long[] INSTANTS = {1768494645000L /* 2026-01-15T16:30:45Z */, 1784133045000L /* 2026-07-15T16:30:45Z */};
    static final String LOCAL = "yyyy-MM-dd HH:mm:ss z Z";

    static DateFormat format(String pattern, Locale l) {
        switch (pattern) {
            case "full": return DateFormat.getDateTimeInstance(DateFormat.FULL, DateFormat.FULL, l);
            case "long": return DateFormat.getDateTimeInstance(DateFormat.LONG, DateFormat.LONG, l);
            case "hide,long": return DateFormat.getTimeInstance(DateFormat.LONG, l);
            default: return new SimpleDateFormat(pattern, l);
        }
    }

    public static void main(String[] args) throws Exception {
        StringBuilder out = new StringBuilder();
        for (String zone : ZONES) {
            TimeZone tz = TimeZone.getTimeZone(zone);
            SimpleDateFormat wall = new SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss");
            wall.setTimeZone(tz);
            for (String tag : TAGS) {
                Locale l = Locale.forLanguageTag(tag.replace('_', '-'));
                for (long millis : INSTANTS) {
                    Date d = new Date(millis);
                    out.append("I\t").append(zone).append('\t').append(tag).append('\t').append(millis).append('\t').append(wall.format(d));
                    for (String p : PATTERNS) {
                        DateFormat f = format(p, l);
                        f.setTimeZone(tz);
                        out.append('\t').append(f.format(d));
                    }
                    out.append('\n');
                }
            }
            SimpleDateFormat local = new SimpleDateFormat(LOCAL, Locale.US);
            local.setTimeZone(tz);
            for (String text : new String[] {"2026-03-08T02:30:00", "2026-11-01T01:30:00", "2026-03-29T01:30:00", "2026-03-29T02:30:00",
                    "2026-10-25T01:30:00", "2026-04-05T01:45:00", "2026-04-05T02:30:00", "2026-10-04T02:15:00", "2026-09-27T02:45:00",
                    "2026-02-15T00:30:00", "1950-06-01T12:00:00"}) {
                out.append("L\t").append(zone).append('\t').append(text).append('\t').append(local.format(wall.parse(text))).append('\n');
            }
        }
        System.out.print(out);
    }
}

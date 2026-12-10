import java.util.*;

/** Prints, for each locale tag and time zone, the names SimpleDateFormat writes for `z` and `zzzz`:
 *  tag TAB zone TAB standard-short TAB standard-long TAB daylight-short TAB daylight-long TAB
 *  the zone whose rules it has (`PST` has America/Los_Angeles's, `EST` is -05:00). */
public class ZoneNames {
    public static void main(String[] args) throws Exception {
        String[] ids = TimeZone.getAvailableIDs();
        Arrays.sort(ids);
        StringBuilder out = new StringBuilder();
        for (String tag : args) {
            Locale l = Locale.forLanguageTag(tag.replace('_', '-'));
            for (String id : ids) {
                TimeZone tz = TimeZone.getTimeZone(id);
                out.append(tag).append('\t').append(id)
                   .append('\t').append(tz.getDisplayName(false, TimeZone.SHORT, l))
                   .append('\t').append(tz.getDisplayName(false, TimeZone.LONG, l))
                   .append('\t').append(tz.getDisplayName(true, TimeZone.SHORT, l))
                   .append('\t').append(tz.getDisplayName(true, TimeZone.LONG, l))
                   .append('\t').append(tz.toZoneId().getId()).append('\n');
            }
        }
        System.out.print(out);
    }
}

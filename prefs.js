import Adw from 'gi://Adw';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk';
import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';

import {SOURCES, builtinPlayer, playerCovered} from './lyrics.js';

const MPRIS_PREFIX = 'org.mpris.MediaPlayer2.';

/** Flat suffix button for a row, named for screen readers; an icon, or a text label when `icon` is null. */
function rowButton(icon, label, onClick, text = null) {
    const button = new Gtk.Button({tooltip_text: label, valign: Gtk.Align.CENTER, css_classes: ['flat']});
    if (icon)
        button.icon_name = icon;
    else
        button.label = text;
    button.update_property([Gtk.AccessibleProperty.LABEL], [label]);
    button.connect('clicked', onClick);
    return button;
}

export default class LyricsIslandPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const settings = this.getSettings();
        const cancellable = new Gio.Cancellable();
        const page = new Adw.PreferencesPage();

        const spin = (group, key, title, subtitle, lower, upper, step) => {
            const row = Adw.SpinRow.new_with_range(lower, upper, step);
            row.title = title;
            row.subtitle = subtitle;
            settings.bind(key, row, 'value', Gio.SettingsBindFlags.DEFAULT);
            group.add(row);
        };

        const appearance = new Adw.PreferencesGroup({title: 'Appearance'});
        const themes = ['system', 'dark', 'light'];
        const theme = new Adw.ComboRow({
            title: 'Theme',
            subtitle: 'Follow system uses the desktop light or dark style',
            model: Gtk.StringList.new(['Follow system', 'Dark', 'Light']),
            selected: Math.max(0, themes.indexOf(settings.get_string('theme'))),
        });
        theme.connect('notify::selected', () => settings.set_string('theme', themes[theme.selected]));
        appearance.add(theme);
        const karaoke = new Adw.SwitchRow({
            title: 'Karaoke highlight',
            subtitle: 'Fill the current line word by word when the lyrics have word timing',
        });
        settings.bind('karaoke', karaoke, 'active', Gio.SettingsBindFlags.DEFAULT);
        appearance.add(karaoke);
        spin(appearance, 'max-width', 'Maximum width', 'Widest the collapsed island grows, in pixels', 200, 1400, 10);
        spin(appearance, 'font-size', 'Font size', 'Lyric text in the collapsed island, in points', 8, 18, 1);

        const timing = new Adw.PreferencesGroup({title: 'Timing'});
        spin(timing, 'lyric-offset', 'Lyric offset', 'Milliseconds; positive values show lines earlier', -5000, 5000, 50);

        const players = new Adw.PreferencesGroup({
            title: 'Players',
            description: 'Lyrics show for the apps and websites switched on. Higher in the list wins when several play.',
        });
        const addEntry = new Adw.EntryRow({title: 'App name'});
        const addButton = rowButton(null, 'Add app', () => addEntry.emit('entry-activated'), 'Add app');
        addButton.sensitive = false;
        addEntry.add_suffix(addButton);
        const running = new Adw.PreferencesGroup({
            title: 'Other running players',
            description: 'Open now but not in the list above',
        });
        let runningPlayers = [];
        let rows = [];
        let switches = [];
        let shownNames = null;

        // [[name, enabled], ...] in priority order.
        const list = () => settings.get_value('players').deepUnpack();
        const store = entries => settings.set_value('players', new GLib.Variant('a(sb)', entries));
        const add = name => {
            name = name.trim();
            if (name && !list().some(([n]) => n.toLowerCase() === name.toLowerCase()))
                store([...list(), [name, true]]);
        };
        addEntry.connect('changed', () => {
            addButton.sensitive = addEntry.text.trim() !== '';
        });
        addEntry.connect('entry-activated', () => {
            add(addEntry.text);
            addEntry.text = '';
            addEntry.grab_focus();
        });

        // Rows are rebuilt when names change; a toggle only moves its switch, so keyboard focus stays put.
        const rebuild = () => {
            const entries = list();
            const names = entries.map(([n]) => n).join('\n');
            if (names === shownNames) {
                entries.forEach(([, on], i) => {
                    switches[i].active = on;
                });
                return;
            }
            shownNames = names;
            rows.forEach(([group, row]) => group.remove(row));
            rows = [];
            switches = [];
            const put = (group, row) => {
                group.add(row);
                rows.push([group, row]);
            };
            entries.forEach(([name, enabled], i) => {
                const builtin = builtinPlayer(name);
                const row = new Adw.ActionRow({
                    title: GLib.markup_escape_text(name, -1),
                    subtitle: !builtin ? 'Custom app' : builtin.site ? 'App and website' : 'App',
                });
                if (!builtin) {
                    row.add_suffix(rowButton('user-trash-symbolic', `Remove ${name}`,
                        () => store(list().filter((_, j) => j !== i))));
                }
                const toggle = new Gtk.Switch({active: enabled, valign: Gtk.Align.CENTER});
                toggle.connect('notify::active', () => {
                    const now = list();
                    if (now[i] && now[i][1] !== toggle.active)
                        store(now.map((e, j) => j === i ? [e[0], toggle.active] : e));
                });
                row.add_suffix(toggle);
                row.activatable_widget = toggle;
                switches.push(toggle);
                put(players, row);
            });
            put(players, addEntry);
            showRunning();
        };
        const runningRows = [];
        const showRunning = () => {
            runningRows.splice(0).forEach(row => running.remove(row));
            const entries = list();
            const others = runningPlayers.filter(p => !playerCovered(entries, p.bus, p.identity));
            for (const p of others) {
                const label = p.identity || p.bus.slice(MPRIS_PREFIX.length);
                const row = new Adw.ActionRow({title: GLib.markup_escape_text(label, -1), subtitle: p.bus});
                row.add_suffix(rowButton(null, `Follow ${label}`, () => add(label), 'Follow'));
                running.add(row);
                runningRows.push(row);
            }
            running.visible = others.length > 0;
        };

        const sources = new Adw.PreferencesGroup({
            title: 'Lyrics sources',
            description: 'Tried in this order. The first result with word timing wins; otherwise the first line-synced one.',
        });
        sources.add(new Adw.ActionRow({title: 'Lookup order', subtitle: SOURCES.join(' → ')}));

        for (const group of [appearance, timing, players, running, sources])
            page.add(group);
        window.add(page);

        rebuild();
        const playersId = settings.connect('changed::players', rebuild);

        // Running MPRIS players and their app names, for one-click adding.
        const call = (name, path, iface, method, args, type) => new Promise((resolve, reject) =>
            Gio.DBus.session.call(name, path, iface, method, args, new GLib.VariantType(type),
                Gio.DBusCallFlags.NONE, 1000, cancellable, (conn, res) => {
                    try {
                        resolve(conn.call_finish(res).recursiveUnpack()[0]);
                    } catch (e) {
                        reject(e);
                    }
                }));
        call('org.freedesktop.DBus', '/org/freedesktop/DBus', 'org.freedesktop.DBus', 'ListNames', null, '(as)')
            .then(names => Promise.all(names.filter(n => n.startsWith(MPRIS_PREFIX)).map(bus =>
                call(bus, '/org/mpris/MediaPlayer2', 'org.freedesktop.DBus.Properties', 'Get',
                    new GLib.Variant('(ss)', ['org.mpris.MediaPlayer2', 'Identity']), '(v)')
                    .catch(() => '')
                    .then(identity => ({bus, identity: String(identity)})))))
            .then(found => {
                runningPlayers = found;
                showRunning();
            })
            .catch(e => {
                if (!e.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.CANCELLED))
                    console.warn(`[lyrics-island] prefs running players: ${e.message}`);
            });

        window.connect('close-request', () => {
            cancellable.cancel();
            settings.disconnect(playersId);
            return false;
        });
        window._settings = settings;
    }
}

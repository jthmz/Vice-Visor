using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Security.Cryptography;
using System.Text;

namespace ViceVisorMods
{
    // The mod and the F10 menu share this file. Keep comments, line endings,
    // spelling, the mod's recovery flags and any other settings intact.
    internal sealed class SwapSettings
    {
        public bool Enabled = true, Wardrobe = true, LuciaClothes, SwapPlaces = true,
                    ModOn = true, WasSwapped;
        public int Look;

        private const int Limit = 64 * 1024;
        private static readonly UTF8Encoding Utf8 = new UTF8Encoding(false, true);
        private string text = "; Mandy Love. To uninstall, switch to Lucia, save and reload once first.\r\n";
        private bool bom;

        private static bool Toggle(string value, string key)
        {
            if (value == "on" || value == "1") return true;
            if (value == "off" || value == "0") return false;
            throw new InvalidDataException("Check the value of " + key + " in protagonist-swap.ini.");
        }

        // Last entry wins on read. Keep legacy aliases in sync on write.
        private static string Key(string line, out int start, out int end)
        {
            start = line.IndexOf('=') + 1;
            end = line.IndexOf(';');
            if (end < 0) end = line.Length;
            if (start == 0 || start > end) return null;
            string key = line.Substring(0, start - 1).Trim().ToLowerInvariant();
            while (start < end && Char.IsWhiteSpace(line[start])) start++;
            while (end > start && Char.IsWhiteSpace(line[end - 1])) end--;
            if (key == "look") return "lucia_look";
            if (key == "lucia_wardrobe") return "wardrobe";
            return key;
        }

        public static SwapSettings Read(string path)
        {
            var result = new SwapSettings();
            if (!ModBackup.Exists(path, false)) return result;
            using (var stream = File.OpenRead(path))
            {
                if (stream.Length > Limit) throw new InvalidDataException("protagonist-swap.ini exceeds 64 KiB.");
                using (var reader = new BinaryReader(stream))
                    result.text = Utf8.GetString(reader.ReadBytes((int)stream.Length));
            }
            result.bom = result.text.StartsWith("\uFEFF", StringComparison.Ordinal);
            if (result.bom) result.text = result.text.Substring(1);
            if (result.text.IndexOf('\0') >= 0 || result.text.Replace("\r\n", "").Contains("\r"))
                throw new InvalidDataException("Expected a UTF-8 protagonist-swap.ini with Windows or Unix line endings.");

            // The mod's prior INIs and F10 default to Lucia's wardrobe.
            result.LuciaClothes = true;
            bool? mandy = null;
            string[] lines = result.text.Split('\n');
            for (int i = 0; i < lines.Length; i++)
            {
                string line = lines[i];
                int start, end;
                string key = Key(line, out start, out end);
                if (key == null) continue;
                string value = line.Substring(start, end - start).ToLowerInvariant();
                // A leading BOM hides the first setting from the mod. In
                // particular, a hidden 'mod=off' must never permit removal.
                bool hidden = i == 0 && result.bom;
                if (hidden && key != "lucia" && key != "lucia_was_swapped") continue;
                switch (key)
                {
                    case "mod": result.ModOn = Toggle(value, key); break;
                    case "lucia":
                        if (value != "mandy" && value != "lucia")
                            throw new InvalidDataException("Another character swap is configured for Lucia.");
                        mandy = hidden || value == "mandy";
                        break;
                    case "lucia_look":
                        if (!Int32.TryParse(value, NumberStyles.None, CultureInfo.InvariantCulture, out result.Look)
                            || result.Look < 0 || result.Look > 8)
                            throw new InvalidDataException("The Mandy outfit number must be 0 through 8 in protagonist-swap.ini.");
                        break;
                    case "wardrobe": result.Wardrobe = value == "auto" || Toggle(value, key); break;
                    case "lucia_clothes": result.LuciaClothes = Toggle(value, key); break;
                    case "swap_places": result.SwapPlaces = Toggle(value, key); break;
                    case "lucia_was_swapped":
                        // The mod never clears this flag, even if another
                        // line in a legacy file says 'no'.
                        result.WasSwapped |= value == "yes" || (value != "no" && Toggle(value, key));
                        break;
                    case "jason":
                        if (value != "jason") throw new InvalidDataException("Another character swap is configured for Jason.");
                        break;
                }
            }
            if (!mandy.HasValue)
                throw new InvalidDataException("Missing Lucia selection. Check protagonist-swap.ini.");
            result.Enabled = result.ModOn && mandy.Value;
            return result;
        }

        private static string OnOff(bool value) { return value ? "on" : "off"; }

        public byte[] Render(bool enabled, int look, bool wardrobe, bool luciaClothes, bool swapPlaces)
        {
            if (look < 0 || look > 8) throw new ArgumentOutOfRangeException("look");
            var values = new Dictionary<string, string> {
                { "mod", OnOff(enabled) }, { "lucia", enabled ? "mandy" : "lucia" },
                { "lucia_look", look.ToString(CultureInfo.InvariantCulture) },
                { "wardrobe", OnOff(wardrobe) }, { "lucia_clothes", OnOff(luciaClothes) },
                { "swap_places", OnOff(swapPlaces) }
            };
            var found = new HashSet<string>();
            string[] lines = text.Split('\n');
            for (int i = 0; i < lines.Length; i++)
            {
                int start, end;
                string key = Key(lines[i], out start, out end);
                string value;
                if (key == null || !values.TryGetValue(key, out value)) continue;
                found.Add(key);
                lines[i] = lines[i].Substring(0, start) + value + lines[i].Substring(end);
            }
            string newline = text.Contains("\r\n") ? "\r\n" : "\n";
            var output = new StringBuilder();
            if (bom)
            {
                // The mod's reader treats a BOM as part of the first key.
                // Keep the BOM but put a blank line before a leading setting.
                output.Append('\uFEFF');
                int start, end;
                if (Key(lines[0], out start, out end) != null) output.Append(newline);
            }
            output.Append(String.Join("\n", lines));
            foreach (var pair in values)
            {
                if (found.Contains(pair.Key)) continue;
                if (output.Length > 0 && output[output.Length - 1] != '\n') output.Append(newline);
                output.Append(pair.Key).Append(" = ").Append(pair.Value).Append(newline);
            }
            byte[] bytes = Utf8.GetBytes(output.ToString());
            if (bytes.Length > Limit) throw new InvalidDataException("Updated protagonist-swap.ini would exceed 64 KiB.");
            return bytes;
        }
    }

    internal static class ModBackup
    {
        private static readonly string[] ModFiles = { "mandy-love.asi", "protagonist-swap.ini" };

        // File.Exists hides access errors. Only a genuinely absent path counts
        // as a fresh install. Check ancestors too, including dangling junctions.
        internal static bool Exists(string path, bool directory)
        {
            string full = Path.GetFullPath(path);
            string parent = Path.GetDirectoryName(full);
            if (parent != null && !Exists(parent, true)) return false;
            FileAttributes attributes;
            try { attributes = File.GetAttributes(full); }
            catch (FileNotFoundException) { return false; }
            catch (DirectoryNotFoundException) { return false; }
            if ((attributes & FileAttributes.ReparsePoint) != 0)
                throw new IOException("A linked path cannot be backed up safely. Check " + full);
            if (((attributes & FileAttributes.Directory) != 0) != directory)
                throw new IOException("Unexpected file or folder. Check " + full);
            return true;
        }

        private static IEnumerable<string> Saves(string directory)
        {
            foreach (string entry in Directory.EnumerateFileSystemEntries(directory))
            {
                FileAttributes attributes = File.GetAttributes(entry);
                if ((attributes & FileAttributes.ReparsePoint) != 0)
                    throw new IOException("Save backup cannot follow links. Check " + entry);
                yield return entry;
                if ((attributes & FileAttributes.Directory) != 0)
                    foreach (string child in Saves(entry)) yield return child;
            }
        }

        // Snapshot relative paths, including empty directories. Re-enumerate
        // after the copy so new, removed or renamed saves invalidate the backup.
        private static Dictionary<string, string> Inventory(string saves, string mods)
        {
            var entries = new Dictionary<string, string>();
            if (Exists(saves, true))
            {
                entries.Add("saves", saves);
                foreach (string entry in Saves(saves))
                    entries.Add("saves" + entry.Substring(saves.Length), entry);
            }
            foreach (string name in ModFiles)
            {
                string path = Path.Combine(mods, name);
                if (Exists(path, false)) entries.Add(Path.Combine("mods", name), path);
            }
            return entries;
        }

        private static string Digest(string path)
        {
            using (var file = File.OpenRead(path))
            using (var sha = SHA256.Create())
                return Convert.ToBase64String(sha.ComputeHash(file));
        }

        private static string Folder(string path)
        {
            if (String.IsNullOrWhiteSpace(path)) throw new ArgumentException("Choose a backup or source folder.");
            string full = Path.GetFullPath(path);
            if (full == Path.GetPathRoot(full)) throw new ArgumentException("Choose a folder below the drive root.");
            return full.TrimEnd(Path.DirectorySeparatorChar);
        }

        public static string Create(string savesDirectory, string backupRoot, string modsDirectory)
        {
            string saves = Folder(savesDirectory);
            string mods = Folder(modsDirectory);
            string root = Folder(backupRoot);
            foreach (string source in new[] { saves, mods })
            {
                if ((root + "\\").StartsWith(source + "\\", StringComparison.OrdinalIgnoreCase))
                    throw new IOException("Choose a backup folder outside the saves and mods folders.");
            }
            var files = Inventory(saves, mods);
            if (!Exists(root, true)) Directory.CreateDirectory(root);
            string name = "before-mandy-" + DateTime.Now.ToString("yyyyMMdd-HHmmss", CultureInfo.InvariantCulture)
                        + "-" + Guid.NewGuid().ToString("N").Substring(0, 12);
            string complete = Path.Combine(root, name);
            string stage = complete + ".partial";
            // Keep Windows read locks through verification. If a save is in
            // use, fail before publishing a mix of old and new save slots.
            var held = new List<FileStream>();
            try
            {
                foreach (string path in files.Values)
                {
                    FileAttributes attributes = File.GetAttributes(path);
                    if ((attributes & FileAttributes.ReparsePoint) != 0)
                        throw new IOException("Backup cannot follow links. Check " + path);
                    if ((attributes & FileAttributes.Directory) == 0) held.Add(File.OpenRead(path));
                }
                Directory.CreateDirectory(Path.Combine(stage, "mods"));
                foreach (var pair in files)
                {
                    string target = Path.Combine(stage, pair.Key);
                    if ((File.GetAttributes(pair.Value) & FileAttributes.Directory) != 0)
                        Directory.CreateDirectory(target);
                    else
                    {
                        Directory.CreateDirectory(Path.GetDirectoryName(target));
                        File.Copy(pair.Value, target, false);
                        if (Digest(pair.Value) != Digest(target))
                            throw new IOException("Could not verify the backup of " + pair.Key + ". Try again.");
                    }
                }
                var current = Inventory(saves, mods);
                if (current.Count != files.Count || !new HashSet<string>(current.Keys).SetEquals(files.Keys))
                    throw new IOException("Saves or mods changed during backup. Try again.");
                // Interrupted copies retain the .partial suffix. A complete
                // backup only appears once every file has verified.
                Directory.Move(stage, complete);
                return complete;
            }
            finally { foreach (var file in held) file.Dispose(); }
        }
    }
}

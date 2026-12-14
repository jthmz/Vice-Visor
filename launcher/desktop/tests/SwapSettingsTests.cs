// Compile with mods/SwapSettings.cs alone. All fixtures are synthetic.
using System;
using System.IO;
using System.Linq;
using System.Text;
using ViceVisorMods;

internal static class SwapSettingsTests
{
    private static string home;
    private static string ini;
    private static readonly UTF8Encoding Utf8 = new UTF8Encoding(false, true);

    private static void Check(bool ok, string message)
    {
        if (!ok) throw new Exception(message);
    }

    private static void Expect<T>(Action test) where T : Exception
    {
        try { test(); }
        catch (T) { return; }
        throw new Exception("Expected " + typeof(T).Name);
    }

    private static void FreshInstall()
    {
        var fresh = SwapSettings.Read(ini);
        Check(fresh.Enabled && fresh.ModOn && fresh.Look == 0 && fresh.Wardrobe
            && !fresh.LuciaClothes && fresh.SwapPlaces && !fresh.WasSwapped, "Fresh default changed");
        File.WriteAllBytes(ini, fresh.Render(true, 0, true, false, true));
        var first = SwapSettings.Read(ini);
        Check(first.Enabled && first.Look == 0 && first.Wardrobe && !first.LuciaClothes
            && first.SwapPlaces && !first.WasSwapped, "First installation should enable Mandy");
        File.WriteAllBytes(ini, first.Render(false, 8, false, true, false));
        var off = SwapSettings.Read(ini);
        Check(!off.Enabled && !off.ModOn && off.Look == 8 && !off.Wardrobe && off.LuciaClothes
            && !off.SwapPlaces && File.ReadAllText(ini).Contains("lucia = lucia"), "Restore Lucia");
        File.WriteAllBytes(ini, off.Render(true, 6, true, false, true));
        Check(SwapSettings.Read(ini).Enabled, "Mandy should re-enable");
        Expect<ArgumentOutOfRangeException>(() => off.Render(true, -1, true, false, true));
        Expect<ArgumentOutOfRangeException>(() => off.Render(true, 9, true, false, true));
    }

    private static void PreserveCommentsAndRecovery()
    {
        const string text = "; settings = ignored\r\n\tmod = on ; switch\nLUCIA=Mandy\t; lead\r\n"
            + "lucia_look = 6\r\nwardrobe = on\r\nlucia_clothes = off\r\njason = jason\r\n"
            + "swap_places = on\r\nlucia_was_swapped = yes\r\nfuture_setting = \u2605";
        File.WriteAllText(ini, text, new UTF8Encoding(true));
        var current = SwapSettings.Read(ini);
        Check(current.Enabled && current.Look == 6 && current.WasSwapped, "Mandy outfit 7");
        string expected = text.Replace("mod = on", "mod = off").Replace("LUCIA=Mandy", "LUCIA=lucia")
            .Replace("lucia_look = 6", "lucia_look = 7");
        var bytes = current.Render(false, 7, true, false, true);
        Check(bytes.SequenceEqual(Utf8.GetBytes("\uFEFF" + expected)), "Changed other settings, BOM or comments");
        File.WriteAllBytes(ini, bytes);
        var after = SwapSettings.Read(ini);
        Check(!after.Enabled && !after.ModOn && after.WasSwapped, "Never clear the mod's recovery flag");
    }

    private static void AliasesAndMissingKeys()
    {
        File.WriteAllText(ini, "MOD=0\nlucia=mandy\nlook=2\nlucia_look=6\nLOOK=8\n;mod=1", Utf8);
        var current = SwapSettings.Read(ini);
        Check(!current.Enabled && current.Look == 8, "Last entry wins");
        string result = Utf8.GetString(current.Render(true, 4, true, true, false));
        Check(result.StartsWith("MOD=on\nlucia=mandy\nlook=4\nlucia_look=4\nLOOK=4\n;mod=1\n")
            && result.Contains("wardrobe = on\n") && result.Contains("lucia_clothes = on\n")
            && result.Contains("swap_places = off\n") && !result.Contains("\r"), "Alias rewrite or appended keys");
        File.WriteAllText(ini, "mod=on\nlucia=lucia", Utf8);
        Check(!SwapSettings.Read(ini).Enabled && SwapSettings.Read(ini).ModOn, "Mod on but Lucia selected");
        File.WriteAllText(ini, "mod=off\nlucia=mandy\nwardrobe=off\nlucia_wardrobe=auto\nlucia_was_swapped=1\nlucia_was_swapped=no", new UTF8Encoding(true));
        var legacy = SwapSettings.Read(ini);
        Check(legacy.ModOn && legacy.Wardrobe && legacy.WasSwapped, "Leading BOM must not let a hidden mod=off permit removal");
        string rewritten = Utf8.GetString(legacy.Render(true, 0, false, true, true));
        Check(rewritten.StartsWith("\uFEFF\nmod=on\nlucia=mandy\nwardrobe=off\nlucia_wardrobe=off\n"),
            "BOM must not hide the first key from the mod's reader");
    }

    private static void RejectWrongSettings()
    {
        foreach (string text in new[] { "", "; lucia=mandy", "lucia=other", "lucia=mandy\nmod=maybe",
            "lucia=mandy\nlook=9", "lucia=mandy\nlucia_look=-1", "lucia=mandy\njason=other",
            "lucia=mandy\nlucia_was_swapped=unknown", "lucia=mandy\0", "lucia=mandy\rmod=on",
            new string('x', 65537) })
        {
            File.WriteAllText(ini, text, Utf8);
            Expect<InvalidDataException>(() => SwapSettings.Read(ini));
            Check(File.ReadAllText(ini) == text, "Invalid INI was changed");
        }
        File.WriteAllBytes(ini, new byte[] { 0xFF, 0xFE, 0x01 });
        Expect<DecoderFallbackException>(() => SwapSettings.Read(ini));
        Expect<IOException>(() => SwapSettings.Read(home));
        File.WriteAllText(ini, "lucia=mandy\n;" + new string('x', 65523), Utf8);
        var nearLimit = SwapSettings.Read(ini);
        Expect<InvalidDataException>(() => nearLimit.Render(true, 0, true, false, true));
    }

    private static void VerifiedBackups()
    {
        string saves = Path.Combine(home, "saves");
        string root = Path.Combine(home, "backups");
        string mods = Path.Combine(home, "mods");
        string empty = ModBackup.Create(saves, root, mods);
        Check(Directory.Exists(empty) && !Directory.Exists(saves) && !Directory.Exists(mods),
            "Missing source folders must not be created");
        Directory.CreateDirectory(Path.Combine(saves, "profile", "empty"));
        Directory.CreateDirectory(mods);
        string save = Path.Combine(saves, "profile", "slot");
        string plugin = Path.Combine(mods, "mandy-love.asi");
        string config = Path.Combine(mods, "protagonist-swap.ini");
        File.WriteAllBytes(save, new byte[] { 0, 0xEF, 0xBA });
        File.WriteAllText(plugin, "dummy bytes");
        File.WriteAllText(config, "lucia=mandy");
        File.WriteAllText(Path.Combine(mods, "other.asi"), "unrelated");
        string before = ModBackup.Create(saves, root, mods);
        Check(Directory.Exists(Path.Combine(before, "saves", "profile", "empty")), "Missing empty folder");
        Check(File.ReadAllBytes(Path.Combine(before, "saves", "profile", "slot")).SequenceEqual(File.ReadAllBytes(save)),
            "Missing or corrupted save");
        Check(File.ReadAllText(Path.Combine(before, "mods", "mandy-love.asi")) == File.ReadAllText(plugin)
            && File.ReadAllText(Path.Combine(before, "mods", "protagonist-swap.ini")) == File.ReadAllText(config)
            && Directory.GetFiles(Path.Combine(before, "mods")).Length == 2, "Include only Mandy mod files");
        File.WriteAllText(plugin, "replacement");
        string next = ModBackup.Create(saves, root, mods);
        Check(next != before && File.ReadAllText(Path.Combine(before, "mods", "mandy-love.asi")) == "dummy bytes",
            "A previous backup was overwritten");
        Expect<IOException>(() => ModBackup.Create(saves, Path.Combine(saves, "bad"), mods));
        Expect<IOException>(() => ModBackup.Create(saves, Path.Combine(mods, "bad"), mods));
        Expect<IOException>(() => ModBackup.Create(save, root, mods));
        using (File.Open(save, FileMode.Open, FileAccess.ReadWrite, FileShare.None))
            Expect<IOException>(() => ModBackup.Create(saves, root, mods));
        Check(Directory.GetDirectories(root).Count(path => !path.EndsWith(".partial")) == 3,
            "Failed backup must never look complete");
        Check(File.ReadAllBytes(save).Length == 3, "Source save changed");
    }

    private static int Main()
    {
        home = Directory.CreateDirectory(Path.Combine(Path.GetTempPath(), "vice-visor-swap-" + Guid.NewGuid().ToString("N"))).FullName;
        ini = Path.Combine(home, "protagonist-swap.ini");
        try
        {
            Action[] tests = { FreshInstall, PreserveCommentsAndRecovery, AliasesAndMissingKeys,
                RejectWrongSettings, VerifiedBackups };
            foreach (var test in tests)
            {
                test();
                Console.WriteLine("PASS " + test.Method.Name);
            }
            Console.WriteLine("Mandy Love settings and backup tests passed ({0} groups).", tests.Length);
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine(error);
            return 1;
        }
        finally
        {
            if (Path.GetDirectoryName(home) == Path.GetFullPath(Path.GetTempPath()).TrimEnd('\\')
                && Path.GetFileName(home).StartsWith("vice-visor-swap-", StringComparison.Ordinal))
                Directory.Delete(home, true);
        }
    }
}

// SPDX-License-Identifier: MIT
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Net;
using System.Text;
using System.Windows.Forms;
using System.Xml.Linq;

internal sealed class Launcher : Form
{
    readonly string root = AppDomain.CurrentDomain.BaseDirectory;
    readonly string local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
    readonly Dictionary<string, Control> fields = new Dictionary<string, Control>();
    readonly Dictionary<string, string> defaults = new Dictionary<string, string>();
    readonly TextBox log = new TextBox();
    readonly List<Button> serverButtons = new List<Button>();
    Process serverJob;
    string settingsPath;
    bool closing;

    [STAThread]
    static void Main()
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Application.Run(new Launcher());
    }

    Launcher()
    {
        Text = "Growtopia Launcher";
        Font = new Font("Segoe UI", 10F);
        ClientSize = new Size(1020, 820);
        MinimumSize = new Size(850, 650);
        StartPosition = FormStartPosition.CenterScreen;
        BackColor = Color.FromArgb(244, 247, 250);
        settingsPath = Path.Combine(local, "GrowtopiaRewrite", "launcher-settings.xml");
        var layout = new TableLayoutPanel { Dock = DockStyle.Fill, RowCount = 4, ColumnCount = 1, Padding = new Padding(20) };
        layout.RowStyles.Add(new RowStyle(SizeType.Absolute, 76));
        layout.RowStyles.Add(new RowStyle(SizeType.Percent, 100));
        layout.RowStyles.Add(new RowStyle(SizeType.Absolute, 42));
        layout.RowStyles.Add(new RowStyle(SizeType.Absolute, 112));
        Controls.Add(layout);
        var heading = new Label { Text = "Growtopia Launcher\nRust reconstruction  /  native 2.994  /  private server", Dock = DockStyle.Fill, Font = new Font("Segoe UI", 17F, FontStyle.Bold), ForeColor = Color.FromArgb(23, 66, 88) };
        layout.Controls.Add(heading, 0, 0);
        var tabs = new TabControl { Dock = DockStyle.Fill };
        layout.Controls.Add(tabs, 0, 1);

        var rust = Page(tabs, "Rust client");
        Note(rust, "Launch the standalone Rust client. Save data is read-only; optional export creates a new file.");
        Buttons(rust, new[] { Button("Launch Rust client", LaunchRust) });
        Field(rust, "rustExe", "Executable", Path.Combine(root, "client", "dist", "growtopia-rs.exe"), "file");
        Field(rust, "assets", "Assets folder", Path.Combine(root, "gameFiles/Growtopia v2-994"), "folder");
        Field(rust, "save", "save.dat", Path.Combine(local, "Growtopia", "save.dat"), "file");
        Field(rust, "endpoint", "Server IP:port", "127.0.0.1:17091", null);
        Choice(rust, "protocol", "Protocol", new[] { "5.62", "2.994" }, "5.62");
        Field(rust, "size", "Window size", "1024x768", null);
        Choice(rust, "screen", "Start screen", new[] { "title", "online", "options", "about" }, "online");
        Field(rust, "items", "Items database", Path.Combine(root, "gameFiles/Growtopia v2-994", "items.dat"), "file");
        Field(rust, "media", "Media cache", Path.Combine(local, "GrowtopiaRewrite", "media"), "folder");
        Check(rust, "mute", "Disable audio", false);
        Note(rust, "Advanced options (optional)");
        Field(rust, "login", "Modern login file", "", "file");
        Field(rust, "transfer", "Transfer login file", "", "file");
        Field(rust, "skin", "Skin color (u32)", "", null);
        Field(rust, "export", "Export save to NEW file", "", "save");
        Field(rust, "extra", "Extra Rust arguments", "", null);

        var native = Page(tabs, "Native client (debuggable)");
        Note(native, "Launch the supplied patched Windows 2.994 reference client. An existing native instance is reused.");
        Field(native, "nativeExe", "Patched executable", Path.Combine(root, "patched", "Growtopia-v2.994-debuggable", "Growtopia.debuggable.exe"), "readonly");
        Field(native, "nativeSave", "Native save.dat", Path.Combine(local, "Growtopia", "save.dat"), "readonly");
        Note(native, "The native client chooses its own save location above and may update it during normal use.\nA custom save-path or IP:port command-line override has not been verified for this client.\nThe Rust fields do not change native settings. Native server discovery uses its existing configuration.\nAssets are loaded from the patched executable's directory.");
        Buttons(native, new[] { Button("Launch native client", LaunchNative), Button("Open native save folder", delegate { OpenFolder(Path.Combine(local, "Growtopia")); }) });

        var server = Page(tabs, "Private server");
        Note(server, "Server uses the Protocol selected on the Rust client tab. Starting a client is always a separate action.\nStop the server before changing its settings; closing this launcher leaves games and server running.");
        Field(server, "port", "Game UDP port", "17091", null);
        Field(server, "http", "Discovery HTTP port", "80", null);
        Field(server, "serverAssets", "Server game folder", Path.Combine(root, "gameFiles/Growtopia v2-994"), "folder");
        Field(server, "serverItems", "Items override (optional)", "", "file");
        Field(server, "logs", "Capture/log folder", Path.Combine(root, "GrowtopiaServer", "server", "logs"), "folder");
        Note(server, "HTTP 0 disables discovery. The Rust client can connect directly to the UDP port.\nThe native client needs its discovery configuration and compatible HTTP listener.\nChanging the UDP port also updates the local Rust endpoint when you click Use port in Rust.\nCapture logs can include login and chat data; keep them local.");
        var start = Button("Start server", delegate { Server(false, false); });
        var stop = Button("Stop server", delegate { Server(true, false); });
        var rebuild = Button("Rebuild + start", delegate { Server(false, true); });
        serverButtons.AddRange(new[] { start, stop, rebuild });
        Buttons(server, new[] { start, stop, rebuild });
        Buttons(server, new[] { Button("Use port in Rust", delegate { int port = Port("port", false); fields["endpoint"].Text = "127.0.0.1:" + port; Log("Rust endpoint updated. Launch Rust to apply it."); }), Button("Open server logs", delegate { OpenFolder(Value("logs")); }) });

        var footer = new FlowLayoutPanel { Dock = DockStyle.Fill };
        footer.Controls.Add(Button("Save settings", SaveSettings));
        footer.Controls.Add(Button("Restore defaults", delegate { foreach (var entry in defaults) Set(entry.Key, entry.Value); Log("Defaults restored. Click Save settings to keep them."); }));
        layout.Controls.Add(footer, 0, 2);
        log.Dock = DockStyle.Fill;
        log.Multiline = true;
        log.ReadOnly = true;
        log.ScrollBars = ScrollBars.Vertical;
        log.BackColor = Color.White;
        log.Font = new Font("Consolas", 9F);
        log.AccessibleName = "Launcher activity";
        layout.Controls.Add(log, 0, 3);
        string classic = Path.Combine(root, "gameFiles/Growtopia v2-994");
        string modern = Path.Combine(local, "Growtopia");
        string modernItems = Path.Combine(modern, "cache", "items.dat");
        if (File.Exists(modernItems) && File.Exists(Path.Combine(modern, "interface", "large", "game_title.rttex"))) {
            defaults["assets"] = defaults["serverAssets"] = modern;
            defaults["items"] = defaults["serverItems"] = modernItems;
            Action applyProfile = delegate {
                bool useModern = Value("protocol") == "5.62";
                foreach (string key in new[] { "assets", "serverAssets" }) {
                    string current = Value(key);
                    if (current.Equals(classic, StringComparison.OrdinalIgnoreCase) || current.Equals(modern, StringComparison.OrdinalIgnoreCase))
                        Set(key, useModern ? modern : classic);
                }
                foreach (string key in new[] { "items", "serverItems" }) {
                    string current = Value(key);
                    string legacy = Path.Combine(classic, "items.dat");
                    if (current.Equals(legacy, StringComparison.OrdinalIgnoreCase) || current.Equals(modernItems, StringComparison.OrdinalIgnoreCase)
                        || (key == "serverItems" && current.Length == 0 && Value("serverAssets") == modern))
                        Set(key, useModern ? modernItems : (key == "items" ? legacy : ""));
                }
            };
            LoadSettings();
            applyProfile();
            ((ComboBox)fields["protocol"]).SelectedIndexChanged += delegate { applyProfile(); };
        } else {
            LoadSettings();
        }
        Log("Ready. Settings are saved on launch, on Save settings, and when closing.");
        FormClosing += delegate(object sender, FormClosingEventArgs e) {
            if (serverJob != null && !serverJob.HasExited) {
                e.Cancel = true;
                Log("Wait for the current server operation to finish before closing.");
                return;
            }
            try { SaveSettings(); } catch (Exception ex) { Log(ex.Message); }
            closing = true;
        };
    }

    TableLayoutPanel Page(TabControl tabs, string title)
    {
        var page = new TabPage(title) { BackColor = Color.White, Padding = new Padding(12) };
        tabs.TabPages.Add(page);
        var scroll = new Panel { Dock = DockStyle.Fill, AutoScroll = true };
        page.Controls.Add(scroll);
        var table = new TableLayoutPanel { Dock = DockStyle.Top, AutoSize = true, AutoSizeMode = AutoSizeMode.GrowAndShrink, ColumnCount = 3, Padding = new Padding(4) };
        table.ColumnStyles.Add(new ColumnStyle(SizeType.Absolute, 190));
        table.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100));
        table.ColumnStyles.Add(new ColumnStyle(SizeType.Absolute, 86));
        scroll.Controls.Add(table);
        return table;
    }
    void Row(TableLayoutPanel table, Control label, Control control, Control browse)
    {
        int row = table.RowCount++;
        table.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        label.Margin = new Padding(3, 9, 3, 7);
        table.Controls.Add(label, 0, row);
        control.Margin = new Padding(3, 6, 3, 6);
        control.Anchor = AnchorStyles.Left | AnchorStyles.Right;
        table.Controls.Add(control, 1, row);
        if (browse != null) table.Controls.Add(browse, 2, row);
    }
    void Note(TableLayoutPanel table, string text)
    {
        int row = table.RowCount++;
        table.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        var note = new Label { Text = text, AutoSize = true, MaximumSize = new Size(710, 0), ForeColor = Color.FromArgb(65, 86, 100), Margin = new Padding(3, 8, 3, 14) };
        table.Controls.Add(note, 0, row);
        table.SetColumnSpan(note, 3);
    }
    void Field(TableLayoutPanel table, string key, string label, string value, string browse)
    {
        var box = new TextBox { Text = value, AccessibleName = label, ReadOnly = browse == "readonly" };
        fields.Add(key, box);
        defaults.Add(key, value);
        Button picker = browse == null || browse == "readonly" ? null : Button("Browse...", delegate { Browse(box, browse); });
        Row(table, new Label { Text = label, AutoSize = true }, box, picker);
    }
    void Choice(TableLayoutPanel table, string key, string label, string[] values, string value)
    {
        var box = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, AccessibleName = label };
        box.Items.AddRange(values);
        box.SelectedItem = value;
        fields.Add(key, box); defaults.Add(key, value);
        Row(table, new Label { Text = label, AutoSize = true }, box, null);
    }
    void Check(TableLayoutPanel table, string key, string label, bool value)
    {
        var box = new CheckBox { Text = label, AutoSize = true, Checked = value };
        fields.Add(key, box); defaults.Add(key, value.ToString());
        Row(table, new Label(), box, null);
    }
    Button Button(string text, Action action)
    {
        var button = new Button { Text = text, AutoSize = true, MinimumSize = new Size(80, 30), Padding = new Padding(6, 0, 6, 0), Margin = new Padding(3, 4, 6, 4) };
        button.Click += delegate { try { action(); } catch (Exception ex) { Log("Error: " + ex.Message); MessageBox.Show(this, ex.Message, "Launcher", MessageBoxButtons.OK, MessageBoxIcon.Warning); } };
        return button;
    }
    void Buttons(TableLayoutPanel table, Button[] buttons)
    {
        var panel = new FlowLayoutPanel { AutoSize = true, Dock = DockStyle.Fill, Margin = new Padding(0, 8, 0, 8) };
        panel.Controls.AddRange(buttons);
        int row = table.RowCount++;
        table.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        table.Controls.Add(panel, 0, row); table.SetColumnSpan(panel, 3);
    }
    void Browse(TextBox box, string kind)
    {
        if (kind == "folder") {
            using (var dialog = new FolderBrowserDialog { SelectedPath = Directory.Exists(box.Text) ? box.Text : root })
                if (dialog.ShowDialog(this) == DialogResult.OK) box.Text = dialog.SelectedPath;
        } else if (kind == "save") {
            using (var dialog = new SaveFileDialog { Filter = "Save data (*.dat)|*.dat|All files (*.*)|*.*", OverwritePrompt = true })
                if (dialog.ShowDialog(this) == DialogResult.OK) box.Text = dialog.FileName;
        } else {
            using (var dialog = new OpenFileDialog { Filter = "All files (*.*)|*.*", CheckFileExists = true, FileName = box.Text })
                if (dialog.ShowDialog(this) == DialogResult.OK) box.Text = dialog.FileName;
        }
    }
    string Value(string key) { return fields[key].Text.Trim(); }
    void Set(string key, string value)
    {
        var check = fields[key] as CheckBox;
        var combo = fields[key] as ComboBox;
        if (check != null) check.Checked = value == "True";
        else if (combo != null) { if (combo.Items.Contains(value)) combo.SelectedItem = value; }
        else if (!((TextBox)fields[key]).ReadOnly) fields[key].Text = value;
    }
    void LoadSettings()
    {
        try {
            if (!File.Exists(settingsPath)) return;
            foreach (var element in XDocument.Load(settingsPath).Root.Elements("setting")) {
                string key = (string)element.Attribute("key");
                if (key != null && fields.ContainsKey(key)) Set(key, element.Value);
            }
        } catch (Exception ex) { Log("Could not load launcher settings: " + ex.Message); }
    }
    void SaveSettings()
    {
        var doc = new XDocument(new XElement("launcher", fields.Select(entry => new XElement("setting", new XAttribute("key", entry.Key), entry.Value is CheckBox ? ((CheckBox)entry.Value).Checked.ToString() : entry.Value.Text))));
        Directory.CreateDirectory(Path.GetDirectoryName(settingsPath));
        string temporary = settingsPath + ".tmp";
        doc.Save(temporary);
        if (File.Exists(settingsPath)) File.Replace(temporary, settingsPath, null);
        else File.Move(temporary, settingsPath);
        Log("Launcher settings saved.");
    }
    void Log(string message)
    {
        if (closing || IsDisposed || string.IsNullOrWhiteSpace(message)) return;
        if (InvokeRequired) {
            try { BeginInvoke(new Action<string>(Log), message); } catch (InvalidOperationException) { }
            return;
        }
        if (log.TextLength > 60000) log.Clear();
        log.AppendText(DateTime.Now.ToString("HH:mm:ss") + "  " + message + Environment.NewLine);
    }
    // Windows CommandLineToArgvW / CRT quoting, including trailing backslashes.
    static string Quote(string value)
    {
        var result = new StringBuilder("\"");
        int slashes = 0;
        foreach (char ch in value) {
            if (ch == '\\') { slashes++; continue; }
            if (ch == '"') { result.Append('\\', slashes * 2 + 1); result.Append(ch); }
            else { result.Append('\\', slashes); result.Append(ch); }
            slashes = 0;
        }
        result.Append('\\', slashes * 2); result.Append('"'); return result.ToString();
    }
    string Arguments(List<string> arguments) { return string.Join(" ", arguments.Select(Quote)); }
    string FilePath(string key, bool optional)
    {
        string path = Value(key);
        if (path.Length == 0 && optional) return path;
        path = Path.GetFullPath(path);
        if (!File.Exists(path)) throw new InvalidOperationException("File not found: " + path);
        return path;
    }
    string Folder(string key)
    {
        string path = Path.GetFullPath(Value(key));
        if (!Directory.Exists(path)) throw new InvalidOperationException("Folder not found: " + path);
        return path;
    }
    int Port(string key, bool allowZero)
    {
        int value;
        if (!int.TryParse(Value(key), out value) || value < (allowZero ? 0 : 1) || value > 65535)
            throw new InvalidOperationException("Enter a valid " + (allowZero ? "0..65535" : "1..65535") + " port.");
        return value;
    }
    void OptionalFile(List<string> args, string key, string flag)
    {
        string value = FilePath(key, true);
        if (value.Length > 0) { args.Add(flag); args.Add(value); }
    }
    void LaunchRust()
    {
        string exe = FilePath("rustExe", false);
        string assets = Folder("assets");
        if (!File.Exists(Path.Combine(assets, "interface", "large", "game_title.rttex"))) throw new InvalidOperationException("Select the original game assets folder.");
        IPEndPoint endpoint;
        // Framework has no IPEndPoint.TryParse; validate host and port separately.
        string endpointText = Value("endpoint");
        int split = endpointText.LastIndexOf(':');
        IPAddress address; int port;
        if (split < 1 || !IPAddress.TryParse(endpointText.Substring(0, split).Trim('[', ']'), out address) || !int.TryParse(endpointText.Substring(split + 1), out port) || port < 0 || port > 65535)
            throw new InvalidOperationException("Server must be IP:port, for example 127.0.0.1:17091 or [::1]:17091.");
        endpoint = new IPEndPoint(address, port);
        var dimensions = Value("size").Split('x');
        int width, height;
        if (dimensions.Length != 2 || !int.TryParse(dimensions[0], out width) || !int.TryParse(dimensions[1], out height) || width < 320 || width > 3840 || height < 240 || height > 2160)
            throw new InvalidOperationException("Window size must be WIDTHxHEIGHT, between 320x240 and 3840x2160.");
        var args = new List<string> { "--server", endpoint.ToString(), "--assets", assets, "--protocol", Value("protocol"), "--size", Value("size"), "--screen", Value("screen") };
        // A missing save is valid: the Rust client then starts with fresh settings.
        if (Value("save").Length > 0) { args.Add("--save"); args.Add(Path.GetFullPath(Value("save"))); }
        OptionalFile(args, "items", "--items");
        OptionalFile(args, "login", "--login-file"); OptionalFile(args, "transfer", "--transfer-login-file");
        if (Value("media").Length > 0) { args.Add("--media-cache"); args.Add(Path.GetFullPath(Value("media"))); }
        if (Value("skin").Length > 0) {
            uint skin;
            if (!uint.TryParse(Value("skin"), out skin)) throw new InvalidOperationException("Skin color must be an unsigned 32-bit decimal value.");
            args.Add("--skin-color"); args.Add(skin.ToString());
        }
        if (Value("export").Length > 0) {
            string export = Path.GetFullPath(Value("export"));
            if (File.Exists(export) || Directory.Exists(export)) throw new InvalidOperationException("Save export must use a NEW file.");
            if (!Directory.Exists(Path.GetDirectoryName(export))) throw new InvalidOperationException("Save export folder does not exist.");
            args.Add("--write-save"); args.Add(export);
        }
        if (((CheckBox)fields["mute"]).Checked) args.Add("--no-audio");
        SaveSettings();
        var info = new ProcessStartInfo(exe, Arguments(args) + (Value("extra").Length > 0 ? " " + fields["extra"].Text : "")) { WorkingDirectory = Path.Combine(root, "client"), UseShellExecute = false };
        Process child = Process.Start(info);
        Log("Rust client started (PID " + child.Id + ").");
        child.Dispose();
    }
    void LaunchNative()
    {
        foreach (string name in new[] { "Growtopia", "Growtopia.debuggable" }) {
            var processes = Process.GetProcessesByName(name);
            bool running = processes.Length > 0;
            foreach (var process in processes) process.Dispose();
            if (running) { Log("Native client is already running; no second instance started."); return; }
        }
        string exe = FilePath("nativeExe", false);
        SaveSettings();
        var child = Process.Start(new ProcessStartInfo(exe) { WorkingDirectory = Path.GetDirectoryName(exe), UseShellExecute = false });
        Log("Patched native client started (PID " + child.Id + ")."); child.Dispose();
    }
    void Server(bool stop, bool rebuild)
    {
        if (serverJob != null && !serverJob.HasExited) throw new InvalidOperationException("A server operation is already in progress.");
        int port = Port("port", false); int http = Port("http", true);
        string assets = stop ? Value("serverAssets") : Folder("serverAssets");
        string items = stop ? Value("serverItems") : FilePath("serverItems", true);
        if (Value("logs").Length == 0) throw new InvalidOperationException("Choose a capture/log folder.");
        var args = new List<string> { "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", Path.Combine(root, "launcher", "server.ps1"), "-Port", port.ToString(), "-HttpPort", http.ToString(), "-Assets", assets, "-CaptureDirectory", Path.GetFullPath(Value("logs")) };
        args.Add("-Protocol"); args.Add(Value("protocol"));
        if (items.Length > 0) { args.Add("-Items"); args.Add(items); }
        if (stop) args.Add("-Stop"); if (rebuild) args.Add("-Rebuild");
        SaveSettings();
        var info = new ProcessStartInfo(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.System), "WindowsPowerShell", "v1.0", "powershell.exe"), Arguments(args)) { WorkingDirectory = root, UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true, RedirectStandardError = true };
        var job = new Process { StartInfo = info, EnableRaisingEvents = true };
        job.OutputDataReceived += delegate(object sender, DataReceivedEventArgs e) { Log(e.Data); };
        job.ErrorDataReceived += delegate(object sender, DataReceivedEventArgs e) { Log(e.Data); };
        job.Exited += delegate {
            try { BeginInvoke(new Action(delegate {
                int code = job.ExitCode;
                Log("Server operation " + (code == 0 ? "completed." : "failed (exit " + code + "). See output above."));
                foreach (var button in serverButtons) button.Enabled = true;
            })); } catch (InvalidOperationException) { }
        };
        foreach (var button in serverButtons) button.Enabled = false;
        serverJob = job;
        try { job.Start(); job.BeginOutputReadLine(); job.BeginErrorReadLine(); }
        catch { serverJob = null; foreach (var button in serverButtons) button.Enabled = true; job.Dispose(); throw; }
        Log(stop ? "Stopping server gracefully..." : "Preparing server; build and readiness output will appear here...");
    }
    void OpenFolder(string path)
    {
        if (!Directory.Exists(path)) throw new InvalidOperationException("Folder does not exist yet: " + path);
        Process.Start(new ProcessStartInfo("explorer.exe", Quote(Path.GetFullPath(path))) { UseShellExecute = true });
    }
}

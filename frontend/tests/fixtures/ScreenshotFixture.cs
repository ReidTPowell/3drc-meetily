// A synthetic window for the opt-in native capture test. No meeting or audio.
using System;
using System.Drawing;
using System.IO;
using System.Windows.Forms;

class ScreenshotFixture : Form {
    readonly string controlFile;
    string scene = "slide-a";
    readonly Timer timer = new Timer();
    ScreenshotFixture(string title, string path) {
        Text = title; controlFile = path;
        ClientSize = new Size(1000, 640);
        DoubleBuffered = true;
        timer.Interval = 100;
        timer.Tick += delegate {
            try {
                string next = File.ReadAllText(controlFile).Trim();
                if (next == "close") { Close(); return; }
                if (scene != next) { scene = next; Invalidate(); }
            } catch (IOException) { }
        };
        timer.Start();
    }
    protected override void OnPaint(PaintEventArgs e) {
        base.OnPaint(e);
        bool second = scene == "slide-b";
        e.Graphics.Clear(second ? Color.AliceBlue : Color.White);
        using (var brush = new SolidBrush(second ? Color.DarkBlue : Color.DarkGreen)) {
            e.Graphics.FillRectangle(brush, 60, 60, 880, 200);
        }
        using (var title = new Font("Arial", 32)) {
            e.Graphics.DrawString(second ? "Slide B: Results" : "Slide A: Agenda", title, Brushes.White, 90, 110);
            e.Graphics.DrawString("Synthetic screenshot test", title, Brushes.Black, 90, 340);
        }
        using (var body = new Font("Arial", 20)) {
            e.Graphics.DrawString(second ? "Decision: release on Friday" : "Discuss the release schedule", body, Brushes.Black, 90, 430);
        }
    }
    [STAThread]
    static void Main(string[] args) {
        if (args.Length == 0) {
            args = new [] { "Meetily screenshot fixture local-test", Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "fixture-control.txt") };
            File.WriteAllText(args[1], "slide-a");
        }
        if (args.Length != 2) return;
        Application.EnableVisualStyles();
        Application.Run(new ScreenshotFixture(args[0], args[1]));
    }
}

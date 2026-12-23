using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Forms;

// Internal retail bundles only. Build twice with the selected DLL embedded.
// The existing Dawn launcher independently verifies the host and DLL pair.
internal static class RetailSwitch {
    static string Hash(byte[] bytes) {
        using (var sha = SHA256.Create())
            return BitConverter.ToString(sha.ComputeHash(bytes)).Replace("-", "").ToLowerInvariant();
    }
    static string Digest(string file) { return Hash(File.ReadAllBytes(file)); }
    static void Require(bool ok, string file) {
        if (!ok) throw new InvalidDataException(file);
    }
    static void Write(string file, byte[] data) {
        string stage = file + "." + Guid.NewGuid().ToString("N");
        try {
            File.WriteAllBytes(stage, data);
            File.Replace(stage, file, null);
        } finally { if (File.Exists(stage)) File.Delete(stage); }
    }
    internal static string Activate(string root, byte[] next) {
        var launcher = Path.Combine(root, "Dawn-" + Bundle.Version + "-EA.exe");
        var dll = Path.Combine(root, "SimCity", "d3d9.dll");
        var installed = Path.Combine(root, ".scp", "installed.json");
        var manifest = Path.Combine(root, ".scp", "manifest.json");
        var settings = Path.Combine(root, "data", "config", "settings.json");
        var exe = Path.Combine(root, "SimCity", "SimCity.exe");
        Require(Digest(exe) == Bundle.Host, exe);
        Require(Digest(launcher) == Bundle.Launcher, launcher);
        string old = Digest(dll), target = Hash(next);
        Require((old == Bundle.Previous || old == Bundle.Rollback || old == Bundle.Next) && target == Bundle.Target, dll);
        var utf = new UTF8Encoding(false,true);
        var list = utf.GetString(File.ReadAllBytes(installed));
        var pattern = new Regex("(\"install_path\"\\s*:\\s*\"SimCity/d3d9.dll\",\\s*\"sha256\"\\s*:\\s*\")" +
            old + "(\",\\s*\"size\"\\s*:\\s*)" + new FileInfo(dll).Length + "(?=,)");
        Require(pattern.Matches(list).Count == 4, installed);
        var updated = utf.GetBytes(pattern.Replace(list, m => m.Groups[1].Value + target +
            m.Groups[2].Value + next.Length));
        var meta = utf.GetString(File.ReadAllBytes(manifest));
        var field = new Regex("(\"installed_sha256\"\\s*:\\s*\")([a-f0-9]{64})\"");
        Require(field.Matches(meta).Count == 1, manifest);
        string prior = field.Match(meta).Groups[2].Value;
        // The original 09 deployment retained the r12 catalogue digest.
        Require(prior == Digest(installed) || (prior == Bundle.Legacy && Digest(installed) == Bundle.Initial), manifest);
        var newMeta = utf.GetBytes(field.Replace(meta, m => m.Groups[1].Value + Hash(updated) + "\""));
        var cfg = utf.GetString(File.ReadAllBytes(settings));
        var version = Bundle.Version + "-EA";
        var newCfg = utf.GetBytes(Regex.Replace(cfg, "(\"(?:name|version_label)\"\\s*:\\s*\"(?:SimCity Dawn )?)(09|10|11|12|13|14|15|16|17|18|19|20|21|22|23|24|25|26|27|28|29|30)-EA\"",
            m => m.Groups[1].Value + version + "\""));
        if (old == target && prior == Hash(updated) && Hash(newCfg)==Digest(settings)) return launcher;
        var archive = Path.Combine(root,"test-archive","switch-" + DateTime.UtcNow.ToString("yyyyMMdd-HHmmss-fffffff"));
        Directory.CreateDirectory(archive);
        var changes = new List<string>();
        try {
            foreach (var p in new[]{dll,installed,manifest,settings}) {
                var backup = Path.Combine(archive,Path.GetFileName(p));
                File.Copy(p,backup);
                Require(Digest(backup)==Digest(p),p);
            }
            Require(Digest(dll)==old && Digest(installed)==Hash(utf.GetBytes(list)) &&
                Digest(manifest)==Hash(utf.GetBytes(meta)) && Digest(settings)==Hash(utf.GetBytes(cfg)), archive);
            var files = new[]{dll,installed,manifest,settings};
            var values = new[]{next,updated,newMeta,newCfg};
            for(int i=0;i<files.Length;i++){
                Write(files[i],values[i]);
                changes.Add(files[i]);
                Require(Digest(files[i])==Hash(values[i]),files[i]);
            }
            var log = new StringBuilder(DateTime.Now.ToString("s")+" Dawn "+version+" runtime pending "+archive);
            foreach(var p in files)log.Append(" "+Path.GetFileName(p)+" "+Digest(Path.Combine(archive,Path.GetFileName(p)))+" -> "+Digest(p));
            File.AppendAllText(Path.Combine(root,"test-archive","MANIFEST.md"),Environment.NewLine+log+Environment.NewLine);
        } catch {
            changes.Reverse();
            foreach(var p in changes) Write(p,File.ReadAllBytes(Path.Combine(archive,Path.GetFileName(p))));
            throw;
        }
        return launcher;
    }
    [STAThread] static void Main() {
        bool zh = System.Globalization.CultureInfo.CurrentUICulture.TwoLetterISOLanguageName=="zh";
        try {
            using(var gate=new System.Threading.Mutex(false,"Local\\OpenSCP-Dawn-EA-Switch")) {
                if(!gate.WaitOne(0))return;
                foreach(var name in new[]{"SimCity","Dawn","Dawn-09-EA","Dawn-10-EA","Dawn-11-EA","Dawn-12-EA","Dawn-13-EA","Dawn-14-EA","Dawn-15-EA","Dawn-16-EA","Dawn-17-EA","Dawn-18-EA","Dawn-19-EA","Dawn-20-EA","Dawn-21-EA","Dawn-22-EA","Dawn-23-EA","Dawn-24-EA","Dawn-25-EA","Dawn-26-EA","Dawn-27-EA","Dawn-28-EA","Dawn-29-EA","Dawn-30-EA"})
                    if(Process.GetProcessesByName(name).Length!=0)
                        throw new IOException(zh?"请先关闭游戏和 Dawn。":"Close SimCity and Dawn first.");
                using(var s=typeof(RetailSwitch).Assembly.GetManifestResourceStream("runtime"))
                using(var r=new BinaryReader(s)){
                    var path=Activate(Bundle.Root,r.ReadBytes((int)s.Length));
                    Process.Start(new ProcessStartInfo(path){WorkingDirectory=Bundle.Root,UseShellExecute=true});
                }
            }
        } catch(Exception e){
            MessageBox.Show((zh?"切换失败，请检查游戏目录。":"Switch failed. Check the game directory.")+"\n"+e.Message,"Dawn EA");
        }
    }
}

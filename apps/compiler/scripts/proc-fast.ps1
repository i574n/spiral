if (-not ('ProcFast' -as [type])) {
    Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Collections.Generic;
public class FastProc {
    public int Id; public int ParentId; public string Name; public int Handles; public int Threads;
    public double KernelSeconds; public double UserSeconds; public DateTime Start;
    public long ReadBytes; public long WriteBytes; public long OtherBytes; public long WorkingSet; public string CommandLine;
}
public static class ProcFast {
    [DllImport("ntdll.dll")] static extern int NtQuerySystemInformation(int c, IntPtr b, int l, out int r);
    [DllImport("ntdll.dll")] static extern int NtQueryInformationProcess(IntPtr h, int c, IntPtr b, int l, out int r);
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(int access, bool inherit, int pid);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern bool GetSystemTimes(out long idle, out long kernel, out long user);
    [StructLayout(LayoutKind.Sequential)] struct MemStatus { public uint Length; public uint Load; public ulong TotalPhys; public ulong AvailPhys; public ulong TotalPage; public ulong AvailPage; public ulong TotalVirtual; public ulong AvailVirtual; public ulong AvailExtended; }
    [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx(ref MemStatus m);
    public static ulong[] Memory() { var m = new MemStatus(); m.Length = (uint)Marshal.SizeOf(typeof(MemStatus)); GlobalMemoryStatusEx(ref m); return new ulong[] { m.TotalPhys, m.AvailPhys, m.Load }; }
    const int Mismatch = unchecked((int)0xC0000004);
    public static int CpuLoad(int sampleMs) {
        long i1, k1, u1, i2, k2, u2;
        GetSystemTimes(out i1, out k1, out u1); System.Threading.Thread.Sleep(sampleMs); GetSystemTimes(out i2, out k2, out u2);
        long total = (k2 - k1) + (u2 - u1); long idle = i2 - i1;
        return total <= 0 ? 0 : (int)Math.Round(100.0 * (total - idle) / total);
    }
    public static string CommandLineOf(int pid) {
        IntPtr h = OpenProcess(0x1000, false, pid); if (h == IntPtr.Zero) return null;
        try {
            int len = 4096;
            for (int tries = 0; tries < 3; tries++) {
                IntPtr buf = Marshal.AllocHGlobal(len);
                try {
                    int ret; int st = NtQueryInformationProcess(h, 60, buf, len, out ret);
                    if (st == Mismatch || st == unchecked((int)0xC0000023)) { len = Math.Max(len * 2, ret + 16); continue; }
                    if (st != 0) return null;
                    int n = Marshal.ReadInt16(buf, 0) & 0xFFFF; IntPtr p = Marshal.ReadIntPtr(buf, 8);
                    return n == 0 ? "" : Marshal.PtrToStringUni(p, n / 2);
                } finally { Marshal.FreeHGlobal(buf); }
            }
            return null;
        } finally { CloseHandle(h); }
    }
    public static List<FastProc> List(bool withCommandLine) {
        int len = 1 << 20; IntPtr buf; int st; int ret;
        while (true) { buf = Marshal.AllocHGlobal(len); st = NtQuerySystemInformation(5, buf, len, out ret); if (st == Mismatch) { Marshal.FreeHGlobal(buf); len = Math.Max(len * 2, ret + 65536); continue; } break; }
        var list = new List<FastProc>();
        try {
            if (st != 0) throw new InvalidOperationException("NtQuerySystemInformation status 0x" + st.ToString("X"));
            long off = 0;
            while (true) {
                IntPtr e = new IntPtr(buf.ToInt64() + off);
                var p = new FastProc();
                p.Threads = Marshal.ReadInt32(e, 4);
                long create = Marshal.ReadInt64(e, 32); p.Start = create > 0 ? DateTime.FromFileTimeUtc(create).ToLocalTime() : DateTime.MinValue;
                p.UserSeconds = Marshal.ReadInt64(e, 40) / 1e7; p.KernelSeconds = Marshal.ReadInt64(e, 48) / 1e7;
                int nameLen = Marshal.ReadInt16(e, 56) & 0xFFFF; IntPtr nameBuf = Marshal.ReadIntPtr(e, 64);
                p.Name = nameLen > 0 ? Marshal.PtrToStringUni(nameBuf, nameLen / 2) : (Marshal.ReadIntPtr(e, 80).ToInt64() == 0 ? "Idle" : "System");
                p.Id = (int)Marshal.ReadIntPtr(e, 80).ToInt64(); p.ParentId = (int)Marshal.ReadIntPtr(e, 88).ToInt64();
                p.Handles = Marshal.ReadInt32(e, 96); p.WorkingSet = Marshal.ReadIntPtr(e, 144).ToInt64();
                p.ReadBytes = Marshal.ReadInt64(e, 232); p.WriteBytes = Marshal.ReadInt64(e, 240); p.OtherBytes = Marshal.ReadInt64(e, 248);
                if (withCommandLine && p.Id > 4) p.CommandLine = CommandLineOf(p.Id);
                list.Add(p);
                int next = Marshal.ReadInt32(e, 0); if (next == 0) break; off += next;
            }
        } finally { Marshal.FreeHGlobal(buf); }
        return list;
    }
}
'@
}
function Get-FastCpuLoad { param([int] $SampleMs = 500) [ProcFast]::CpuLoad($SampleMs) }
function Get-FastMemory { $m = [ProcFast]::Memory(); [pscustomobject]@{ TotalBytes = [long]$m[0]; FreeBytes = [long]$m[1]; LoadPercent = [int]$m[2]; TotalVisibleMemorySizeKB = [long]($m[0] / 1KB); FreePhysicalMemoryKB = [long]($m[1] / 1KB) } }
function Get-FastCpuName { (Get-ItemPropertyValue 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0' ProcessorNameString).Trim() }
function Get-FastWin32Process {
    [CmdletBinding()] param([string] $Filter = '', [int] $OperationTimeoutSec = 0, [string[]] $Property = @())
    $all = foreach ($p in [ProcFast]::List($true)) {
        [pscustomobject]@{ ProcessId = $p.Id; ParentProcessId = $p.ParentId; Name = $p.Name; CommandLine = $p.CommandLine; CreationDate = $p.Start; WorkingSetSize = $p.WorkingSet; UserModeTime = [long]($p.UserSeconds * 1e7); KernelModeTime = [long]($p.KernelSeconds * 1e7); HandleCount = $p.Handles; ReadTransferCount = $p.ReadBytes; WriteTransferCount = $p.WriteBytes; OtherTransferCount = $p.OtherBytes }
    }
    if (-not $Filter) { return $all }
    $clauses = foreach ($c in ($Filter -split '\s+OR\s+')) {
        if ($c -notmatch "^\s*(\w+)\s*(=|LIKE)\s*'?([^']*)'?\s*$") { throw "Get-FastWin32Process: unsupported filter clause '$c'" }
        @{ Field = $Matches[1]; Op = $Matches[2].ToUpper(); Value = $Matches[3] }
    }
    $all | Where-Object { $row = $_; foreach ($c in $clauses) { $v = "$($row.($c.Field))"; if (($c.Op -eq '=' -and $v -eq $c.Value) -or ($c.Op -eq 'LIKE' -and $v -like ($c.Value -replace '%', '*' -replace '_', '?'))) { return $true } }; $false }
}
function Get-FastProcess {
    param([string] $Name = '', [switch] $CommandLine)
    $all = [ProcFast]::List($CommandLine.IsPresent)
    if ($Name) { $all | Where-Object { $_.Name -like $Name } } else { $all }
}

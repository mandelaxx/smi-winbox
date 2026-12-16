using System; using System.ComponentModel; using System.Diagnostics; using System.Drawing; using System.IO; using System.Runtime.InteropServices; using System.Windows.Forms;
class SmiWinBox : Form {
  public SmiWinBox(){
    Text="SMI WinBox"; Width=640; Height=460; StartPosition=FormStartPosition.CenterScreen;
    FormBorderStyle=FormBorderStyle.FixedDialog; MaximizeBox=false; BackColor=Color.White;
    try{ Icon=new Icon(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"smi.ico")); }catch{}
    var logo=new PictureBox{Width=110,Height=110,Left=265,Top=28,SizeMode=PictureBoxSizeMode.Zoom};
    try{ logo.Image=Image.FromFile(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"smi-logo.png")); }catch{}
    Controls.Add(logo);
    AddLabel("SMI WinBox",26,FontStyle.Bold,Color.FromArgb(185,28,28),145);
    AddLabel("settingmikrotikindonesia.com",14,FontStyle.Bold,Color.FromArgb(15,23,42),188);
    AddLabel("WinBox 3.43 patched — anti-relog, siap RouterOS 7.25+",10,FontStyle.Regular,Color.Gray,218);
    AddLabel("Dibuat oleh Muhammad Mandela · Jasa Setting MikroTik",10,FontStyle.Regular,Color.Gray,240);
    AddLabel("Garansi 30 hari · Coba dulu 24 jam tanpa DP",10,FontStyle.Regular,Color.Gray,262);
    var wa=Btn("Chat WhatsApp — Order Jasa",70,310,220,Color.FromArgb(37,211,102),Color.White);
    wa.Click+=(s,e)=>OpenUrl("https://wa.me/6285156228106?text=Halo%2C%20saya%20mau%20order%20jasa%20setting%20MikroTik%20dari%20settingmikrotikindonesia.com","WhatsApp");
    var web=Btn("Website",310,310,110,Color.FromArgb(15,23,42),Color.White);
    web.Click+=(s,e)=>OpenUrl("https://settingmikrotikindonesia.com","website");
    var go=Btn("Mulai",440,310,130,Color.FromArgb(185,28,28),Color.White);
    go.Click+=(s,e)=>StartWinBox();
    AcceptButton=go; go.TabIndex=0; wa.TabIndex=1; web.TabIndex=2; Shown+=(s,e)=>go.Focus();
  }
  void StartWinBox(){
    var dir=AppDomain.CurrentDomain.BaseDirectory;
    var exe=Path.Combine(dir, Environment.Is64BitOperatingSystem && File.Exists(Path.Combine(dir,"winbox64.v3.43p11.exe")) ? "winbox64.v3.43p11.exe" : "winbox32.v3.43.exe");
    if(!File.Exists(exe)){
      MessageBox.Show(this,"File WinBox tidak ditemukan:\n"+exe+"\n\nPastikan paket SMI WinBox diekstrak lengkap satu folder, lalu coba lagi.",
        "SMI WinBox",MessageBoxButtons.OK,MessageBoxIcon.Warning);
      return;
    }
    // Mark of the Web: file hasil unduhan ditandai Zone.Identifier, SmartScreen
    // bisa memblokir exe tanpa tanda tangan. Minta persetujuan eksplisit dulu,
    // jangan diam-diam mencabut tanda dan jangan biarkan user bingung di 1223.
    if(HasMotw(exe)){
      var pilih=MessageBox.Show(this,
        "Windows menandai file WinBox ini sebagai unduhan dari internet (Mark of the Web), jadi SmartScreen bisa memblokirnya.\n\n"+
        "Pastikan paket ini kamu unduh dari github.com/mandelaxx/smi-winbox.\n\n"+
        "Ya = buka blokir file WinBox di folder ini (sama seperti Unblock di Properties), lalu jalankan.\n"+
        "Tidak = jalankan tanpa membuka blokir (bila SmartScreen muncul, pilih More info, lalu Run anyway).\n"+
        "Batal = tidak jadi menjalankan.",
        "SMI WinBox — file unduhan dari internet",MessageBoxButtons.YesNoCancel,MessageBoxIcon.Information);
      if(pilih==DialogResult.Cancel) return;
      if(pilih==DialogResult.Yes){
        bool ok=RemoveMotw(exe);
        foreach(var nama in new[]{"winbox64.v3.43p11.exe","winbox32.v3.43.exe"}){
          var lain=Path.Combine(dir,nama);
          if(File.Exists(lain)) RemoveMotw(lain);
        }
        if(!ok) MessageBox.Show(this,
          "Blokir file belum bisa dibuka otomatis.\n\nCara manual: klik kanan file zip paket ini, pilih Properties, centang Unblock, klik OK, lalu ekstrak ulang. Atau tetap lanjut dan pilih More info > Run anyway bila SmartScreen muncul.",
          "SMI WinBox",MessageBoxButtons.OK,MessageBoxIcon.Warning);
      }
    }
    try{
      Process.Start(new ProcessStartInfo(exe){WorkingDirectory=dir});
      Close();
    }catch(Win32Exception ex){
      // 1223 = ERROR_CANCELLED (UAC/SmartScreen dibatalkan), 5 = akses ditolak
      string sebab = ex.NativeErrorCode==1223
        ? "Windows meminta izin menjalankan WinBox dan izin itu dibatalkan.\n\nKlik Coba Lagi. Bila muncul SmartScreen \"Windows protected your PC\", pilih More info, lalu Run anyway. Bila muncul UAC, pilih Ya."
        : ex.NativeErrorCode==5
        ? "Windows menolak menjalankan WinBox (akses ditolak).\n\nCoba ekstrak paket ke folder lain (mis. Desktop), atau klik kanan SMI-WinBox.exe lalu Run as administrator."
        : "WinBox gagal dijalankan: "+ex.Message+"\n\nKlik Coba Lagi. Bila tetap gagal, ekstrak ulang paketnya lalu jalankan lagi.";
      var r=MessageBox.Show(this,sebab,"SMI WinBox belum bisa dibuka",
        MessageBoxButtons.RetryCancel,MessageBoxIcon.Warning);
      if(r==DialogResult.Retry) StartWinBox();
    }catch(Exception ex){
      var r=MessageBox.Show(this,"WinBox gagal dijalankan: "+ex.Message+"\n\nKlik Coba Lagi. Bila tetap gagal, ekstrak ulang paket SMI WinBox lalu jalankan lagi.",
        "SMI WinBox belum bisa dibuka",MessageBoxButtons.RetryCancel,MessageBoxIcon.Warning);
      if(r==DialogResult.Retry) StartWinBox();
    }
  }
  [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]
  static extern uint GetFileAttributes(string path);
  [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]
  static extern bool DeleteFile(string path);
  static bool HasMotw(string exe){
    try{ return GetFileAttributes(exe+":Zone.Identifier")!=0xFFFFFFFF; }catch{ return false; }
  }
  static bool RemoveMotw(string exe){
    try{ return !HasMotw(exe) || DeleteFile(exe+":Zone.Identifier"); }catch{ return false; }
  }
  void OpenUrl(string url,string nama){
    try{ Process.Start(url); }
    catch(Exception){
      var r=MessageBox.Show(this,"Gagal membuka "+nama+".\n\nAlamatnya:\n"+url+"\n\nKlik Coba Lagi, atau salin alamat itu ke browser.",
        "SMI WinBox",MessageBoxButtons.RetryCancel,MessageBoxIcon.Warning);
      if(r==DialogResult.Retry) OpenUrl(url,nama);
    }
  }
  void AddLabel(string t,float sz,FontStyle st,Color c,int top){
    var l=new Label{Text=t,Font=new Font("Segoe UI",sz,st),ForeColor=c,Width=620,Left=10,Top=top,Height=(int)(sz*1.7),TextAlign=ContentAlignment.MiddleCenter};
    Controls.Add(l);
  }
  Button Btn(string t,int x,int y,int w,Color bg,Color fg){
    var b=new Button{Text=t,Left=x,Top=y,Width=w,Height=44,BackColor=bg,ForeColor=fg,FlatStyle=FlatStyle.Flat,Font=new Font("Segoe UI",10,FontStyle.Bold),Cursor=Cursors.Hand};
    b.FlatAppearance.BorderSize=0; Controls.Add(b); return b;
  }
  [STAThread] static void Main(){
    Application.EnableVisualStyles(); Application.SetCompatibleTextRenderingDefault(false);
    Application.SetUnhandledExceptionMode(UnhandledExceptionMode.CatchException);
    Application.ThreadException+=(s,e)=>MessageBox.Show(
      "Ada kendala tak terduga, tapi aplikasi tidak perlu ditutup paksa.\n\n"+e.Exception.Message+"\n\nCoba lagi, atau hubungi WhatsApp 0851-5622-8106.",
      "SMI WinBox",MessageBoxButtons.OK,MessageBoxIcon.Warning);
    Application.Run(new SmiWinBox());
  }
}

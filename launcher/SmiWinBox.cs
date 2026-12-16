using System; using System.Diagnostics; using System.Drawing; using System.IO; using System.Windows.Forms;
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
    wa.Click+=(s,e)=>Process.Start("https://wa.me/6285156228106?text=Halo%2C%20saya%20mau%20order%20jasa%20setting%20MikroTik%20dari%20settingmikrotikindonesia.com");
    var web=Btn("Website",310,310,110,Color.FromArgb(15,23,42),Color.White);
    web.Click+=(s,e)=>Process.Start("https://settingmikrotikindonesia.com");
    var go=Btn("Mulai",440,310,130,Color.FromArgb(185,28,28),Color.White);
    go.Click+=(s,e)=>{ var dir=AppDomain.CurrentDomain.BaseDirectory;
      var exe=Path.Combine(dir, Environment.Is64BitOperatingSystem && File.Exists(Path.Combine(dir,"winbox64.v3.43p11.exe")) ? "winbox64.v3.43p11.exe" : "winbox32.v3.43.exe");
      Process.Start(new ProcessStartInfo(exe){WorkingDirectory=AppDomain.CurrentDomain.BaseDirectory}); Close(); };
    AcceptButton=go; go.TabIndex=0; wa.TabIndex=1; web.TabIndex=2; Shown+=(s,e)=>go.Focus();
  }
  void AddLabel(string t,float sz,FontStyle st,Color c,int top){
    var l=new Label{Text=t,Font=new Font("Segoe UI",sz,st),ForeColor=c,Width=620,Left=10,Top=top,Height=(int)(sz*1.7),TextAlign=ContentAlignment.MiddleCenter};
    Controls.Add(l);
  }
  Button Btn(string t,int x,int y,int w,Color bg,Color fg){
    var b=new Button{Text=t,Left=x,Top=y,Width=w,Height=44,BackColor=bg,ForeColor=fg,FlatStyle=FlatStyle.Flat,Font=new Font("Segoe UI",10,FontStyle.Bold),Cursor=Cursors.Hand};
    b.FlatAppearance.BorderSize=0; Controls.Add(b); return b;
  }
  [STAThread] static void Main(){ Application.EnableVisualStyles(); Application.SetCompatibleTextRenderingDefault(false); Application.Run(new SmiWinBox()); }
}

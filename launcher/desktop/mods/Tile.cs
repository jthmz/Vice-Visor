using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;

namespace ViceVisorMods
{
    internal enum Style { Normal, Accent, Quiet, Link, Option, Toggle, Photo, Danger, Slot, Coffee }

    // A real Button keeps tab, enter, space, accessible names and disabled behavior.
    internal sealed class Tile : Button
    {
        internal Style Kind;
        internal bool Selected;
        internal string Glyph;
        internal Image Photo;
        private bool hover, down;

        internal Tile(string title, int x, int y, int w, int h, Style style, Action click)
        {
            Text = title;
            Kind = style;
            SetBounds(x,y,w,h);
            Cursor = Cursors.Hand;
            FlatStyle = FlatStyle.Flat;
            TabStop = true;
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
            Click += delegate { click(); };
        }
        protected override void OnMouseEnter(EventArgs e) { hover=true; base.OnMouseEnter(e); Invalidate(); }
        protected override void OnMouseLeave(EventArgs e) { hover=down=false; base.OnMouseLeave(e); Invalidate(); }
        protected override void OnMouseDown(MouseEventArgs e) { down=true; base.OnMouseDown(e); Invalidate(); }
        protected override void OnMouseUp(MouseEventArgs e) { down=false; base.OnMouseUp(e); Invalidate(); }
        protected override void OnGotFocus(EventArgs e) { base.OnGotFocus(e); Invalidate(); }
        protected override void OnLostFocus(EventArgs e) { base.OnLostFocus(e); Invalidate(); }
        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g=e.Graphics;
            Coast.Prep(g);
            Color bg=BackColor, text=Coast.Light, border=BackColor, mint=Coast.Mint;
            bool choice = Kind==Style.Option || Kind==Style.Slot;
            bool hot = hover && Enabled;
            bool line = Kind==Style.Quiet || Kind==Style.Link || Kind==Style.Toggle;
            if (!line) { bg = Coast.C(0x1C2135); border = Coast.C(0x333A54); }
            if (Kind==Style.Danger) text=Coast.Pink;
            if (Kind==Style.Link) text=mint;
            if (Kind==Style.Coffee)
            {
                text=Coast.C(0xFFCC99);
                bg=Coast.C(0x30212A);
                border=Coast.C(0x62404A);
            }
            if (hot)
            {
                bg=Coast.C(down ? 0x38415A : 0x282E46);
                border=line ? bg : Coast.Soft;
            }
            if (choice && Selected)
            {
                bool slot = Kind==Style.Slot;
                text=slot ? Coast.Pink : mint;
                border=text;
                bg=Coast.C(slot ? 0x402038 : 0x16343B);
            }
            if (Kind==Style.Accent)
            {
                bg=hot ? Coast.C(down ? 0x28BB9B : 0x90FFE3) : mint;
                border=bg;
                text=Coast.Ink;
            }
            if (!Enabled)
            {
                if (Kind==Style.Accent) border=bg=Coast.C(0x20363E);
                text=Coast.C(0x828DA9);
            }
            g.Clear(BackColor);
            if (Kind==Style.Photo) DrawPhoto(g,hot);
            else
            {
                Coast.Panel(g,1,1,Width-2,Height-2,8,bg,border);
                if (Kind==Style.Toggle)
                {
                    Color track = Selected ? mint : Coast.C(0x485067);
                    if (!Enabled) track=Coast.C(0x40475D);
                    Coast.Panel(g,5,Height/2-8,29,16,8,track,track);
                    using(var b=new SolidBrush(Selected ? Coast.Ink : Coast.Light))
                        g.FillEllipse(b, Selected ? 20:7,Height/2-6,12,12);
                    Coast.Label(g,Text,42,Height/2-9,13,text);
                }
                else
                {
                    float size=Kind==Style.Accent ? 15 : (Kind==Style.Slot ? 16 : 13.5f);
                    float mid=Width/2f;
                    if (Glyph!=null)
                    {
                        float len;
                        using(var font=new Font("Segoe UI Semibold",size,GraphicsUnit.Pixel))
                            len = g.MeasureString(Text,font,Width,StringFormat.GenericTypographic).Width;
                        Coast.Label(g,Glyph,(Width-len)/2-12,Height/2f-8,15,text,"Segoe MDL2 Assets",true);
                        mid+=11;
                    }
                    Coast.Label(g,Text,mid,(Height-size*1.35f)/2-0.5f,size,text,
                        Kind==Style.Slot ? "Consolas" : "Segoe UI Semibold",true);
                }
            }
            if (Focused && ShowFocusCues)
                using (var box=Coast.Box(3,3,Width-6,Height-6,6))
                using (var pen=new Pen(Kind==Style.Accent ? Coast.Ink : Coast.Light,1.5f))
                { pen.DashStyle=DashStyle.Dot; g.DrawPath(pen,box); }
        }

        private void DrawPhoto(Graphics g, bool hot)
        {
            using (var box=Coast.Box(1,1,Width-2,Height-2,10))
            using (var pen=new Pen(hot ? Coast.Pink : Coast.C(0x51406C),1.25f))
            using (var fill=new LinearGradientBrush(new Point(0,0),new Point(Width,Height),
                Coast.C(0x392046),Coast.C(0x181E39)))
            {
                var state=g.Save();
                g.SetClip(box);
                g.FillRectangle(fill,ClientRectangle);
                if (Photo!=null)
                {
                    float scale=Math.Max((float)Width/Photo.Width,(float)Height/Photo.Height);
                    float w=Photo.Width*scale,h=Photo.Height*scale;
                    g.InterpolationMode=InterpolationMode.HighQualityBicubic;
                    g.DrawImage(Photo,(Width-w)/2,(Height-h)/2,w,h);
                    using(var shade=new SolidBrush(Color.FromArgb(192,Coast.Ink)))
                        g.FillRectangle(shade,0,Height-28,Width,28);
                    Coast.Label(g,"View photo",Width/2,Height-24,13,Coast.Light,"Segoe UI Semibold",true);
                }
                else
                {
                    int mid=Width/2;
                    using (var grid=new Pen(Color.FromArgb(20,193,148,255)))
                        for(int i=0;i<Width+Height;i+=14)
                            g.DrawLine(grid,i,0,i-Height,Height);
                    g.TranslateTransform(0,18);
                    using (var neon=new Pen(Coast.Pink,2.5f))
                    {
                        neon.LineJoin=LineJoin.Round;
                        neon.StartCap=neon.EndCap=LineCap.Round;
                        g.DrawArc(neon,mid-6,30,12,12,180,270);
                        g.DrawLine(neon,mid,42,mid,47);
                        g.DrawPolygon(neon,new[]{new Point(mid,47),new Point(mid+28,63),
                            new Point(mid+28,66),new Point(mid-28,66),new Point(mid-28,63)});
                    }
                    Coast.Label(g,"+  Add photo",mid,87,14,Coast.Light,"Segoe UI Semibold",true);
                    Coast.Label(g,"Your screenshot",mid,109,12,Coast.Soft,"Segoe UI",true);
                }
                g.Restore(state);
                g.DrawPath(pen,box);
            }
        }
    }
}

#!/usr/bin/env python3
"""Generate print.png and demo.gif with PIL (dark UI reflecting the real page)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
PAL="#facc15"; NAME="Disaster Response Robot Planner"; N="2039"; UI="rubble search grid"
ITEMS=['Sector A1', 'Sector A2', 'Sector B1', 'Sector B2', 'Comms relay', 'Medical cache']; VALS=[92, 76, 98, 60, 86, 65]
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def font(s,b=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        try: return ImageFont.truetype(p,s)
        except Exception: pass
    return ImageFont.load_default()
def frame(pulse=0):
    im=Image.new("RGB",(1200,675),(7,11,20)); d=ImageDraw.Draw(im,"RGBA"); c=rgb(PAL)
    d.ellipse([820,-260,1400,320],fill=c+(60,))
    d.rounded_rectangle([40,36,300,84],24,outline=c,width=3); d.text((62,50),f"ARA {N} · 127.0.0.1",font=font(24,True),fill=c)
    d.text((40,105),NAME,font=font(42,True),fill=(238,242,255))
    d.text((40,160),UI+" · EN / PT / ES",font=font(26),fill=(170,180,204))
    d.rounded_rectangle([40,215,560,620],28,fill=(255,255,255,18),outline=(255,255,255,60))
    # hero motif: arcs/bars unique-ish per palette pulse
    for i,v in enumerate(VALS):
        x=80+i*76; h=int(280*min(v,100)/100)+pulse
        d.rounded_rectangle([x,560-h,x+46,560],12,fill=c+(220,))
        d.text((x,575),str(v)+"%",font=font(20,True),fill=(238,242,255))
    d.rounded_rectangle([600,215,1160,620],28,fill=(255,255,255,18),outline=(255,255,255,60))
    y=250
    for name,v in zip(ITEMS,VALS):
        d.text((640,y),name[:28],font=font(25),fill=(238,242,255))
        d.rounded_rectangle([640,y+38,1120,y+56],9,fill=(255,255,255,30))
        d.rounded_rectangle([640,y+38,640+int(480*min(v,100)/100),y+56],9,fill=c+(255,))
        y+=62
    return im
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame().save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(p) for p in (0,10,20,10)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=450,loop=0)
print("assets ok")

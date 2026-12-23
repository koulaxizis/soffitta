# A quiet 30-second loop for the Soffitta video: 96 BPM, soft keys, pad and bass. Synthesised here.
import numpy as np, wave
SR=44100; BPM=96; beat=60/BPM; bar=4*beat; N=int(30*SR)
t=np.arange(N)/SR; out=np.zeros((N,2))
def note(m): return 440*2**((m-69)/12)
def add(start,dur,f,amp,kind,pan=0.0):
    a=int(start*SR); n=int(dur*SR); 
    if a>=N: return
    n=min(n,N-a); tt=np.arange(n)/SR
    if kind=='key':
        env=np.exp(-tt*3.2)*(1-np.exp(-tt*400))
        s=np.sin(2*np.pi*f*tt)+0.35*np.sin(2*np.pi*2*f*tt)*np.exp(-tt*6)+0.12*np.sin(2*np.pi*3*f*tt)*np.exp(-tt*9)
    elif kind=='pad':
        env=np.minimum(1,tt/1.2)*np.minimum(1,(dur-tt)/1.0)
        s=sum(np.sin(2*np.pi*f*d*tt+ph) for d,ph in ((1,0),(1.003,1.1),(0.997,2.3)))/3
        s=s+0.2*np.sin(2*np.pi*2*f*tt)
    else:
        env=np.exp(-tt*1.6)*(1-np.exp(-tt*200))
        s=np.sin(2*np.pi*f*tt)+0.2*np.sin(2*np.pi*2*f*tt)
    s=s*env*amp
    out[a:a+n,0]+=s*(1-pan)/1; out[a:a+n,1]+=s*(1+pan)/1
# chords (MIDI), two bars each: Fmaj9, Am7, Dm9, Gsus, Fmaj9, Cadd9
ch=[[53,57,60,64,67],[57,60,64,67],[50,57,60,64,65],[55,60,62,67],[53,57,60,64,67],[48,55,60,62,64]]
for i,c in enumerate(ch):
    s0=i*2*bar
    for m in c[1:]: add(s0,2*bar+0.8,note(m),0.05,'pad',pan=0.25*np.sin(m))
    add(s0,2*bar,note(c[0]-12),0.16,'bass'); add(s0+bar,bar,note(c[0]-12),0.12,'bass')
    arp=c[1:]+[c[2]+12]
    for k in range(16):  # eighth-note arpeggio, two bars
        m=arp[(k*2+ (k//4))%len(arp)]+12
        add(s0+k*beat/2,1.4,note(m),0.065 if k%2==0 else 0.045,'key',pan=(-0.35 if k%2 else 0.35))
# simple stereo delay for space
d=int(beat*0.75*SR); wet=np.zeros_like(out); wet[d:,0]=out[:-d,1]*0.28; wet[d:,1]=out[:-d,0]*0.28
out=out+wet
fade_in=np.minimum(1,t/0.8); fade_out=np.minimum(1,(30-t)/2.5); out*= (fade_in*fade_out)[:,None]
out/=np.max(np.abs(out))*1.12
import os; os.makedirs(os.path.join(os.path.dirname(os.path.abspath(__file__)),'work'),exist_ok=True)
w=wave.open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'work','music.wav'),'wb'); w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR)
w.writeframes((out*32767).astype('<i2').tobytes()); w.close()

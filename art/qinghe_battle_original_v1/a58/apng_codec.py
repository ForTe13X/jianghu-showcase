"""Integer RGBA APNG export adapted from the verified A57 exact-rational codec."""
from fractions import Fraction
import struct,zlib

def chunk(name,data):
    return struct.pack('>I',len(data))+name+data+struct.pack('>I',zlib.crc32(name+data)&0xffffffff)

def exact_apng(frames,durations,plays):
    assert len(frames)==len(durations)>1 and type(plays) is int and plays>=0
    w,h=frames[0].size
    result=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,6,0,0,0))+chunk(b'acTL',struct.pack('>II',len(frames),plays))
    seq=0
    for i,(frame,delay) in enumerate(zip(frames,durations)):
        assert frame.mode=='RGBA' and frame.size==(w,h)
        f=Fraction(delay);assert 0<f and f.numerator<=65535 and f.denominator<=65535
        result+=chunk(b'fcTL',struct.pack('>IIIIIHHBB',seq,w,h,0,0,f.numerator,f.denominator,0,0));seq+=1
        pixels=frame.tobytes()
        scan=b''.join(b'\0'+pixels[y*w*4:(y+1)*w*4] for y in range(h))
        compressed=zlib.compress(scan,9)
        if i==0:result+=chunk(b'IDAT',compressed)
        else:result+=chunk(b'fdAT',struct.pack('>I',seq)+compressed);seq+=1
    return result+chunk(b'IEND',b'')

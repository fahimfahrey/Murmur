import audioop,sys,wave
from pathlib import Path
from speech import recognize, stream
from io import BytesIO
root=Path(sys.argv[1])
for lang,file,expected in [('bn','1','দেশের'),('en','2','your country')]:
    with wave.open(str(Path(sys.argv[2])/(file+'.wav'))) as source:
        data=source.readframes(source.getnframes())
        assert source.getnchannels()==1 and source.getsampwidth()==2
        pcm=audioop.ratecv(data,2,1,source.getframerate(),16000,None)[0]
        assert expected in recognize(root,lang,pcm)
        previews=[]
        final,count=stream(root,lang,BytesIO(pcm),previews.append,lambda:False)
        assert previews and expected in final and count==len(pcm)
        pieces=[]
        tail,count=stream(root,lang,BytesIO(pcm),pieces.append,lambda:False,direct=True)
        assert pieces and ("".join(pieces)+tail).casefold()==final.casefold()
        print(lang,'passed')
assert recognize(root,'en',bytes(32000))==''
print('silence passed')

# Peças da folha Sun City 32x32 (pacote em pixelartpack, fora do Git):
# região aproximada (em blocos) -> recorte justo.
from PIL import Image, ImageDraw
import numpy as np
import os
PACK=os.environ.get('PIXELARTPACK', os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'pixelartpack'))
SHEET=os.path.join(PACK,'Raven Fantasy - 2D PixelArt Tileset and Sprites - Sun City','All Tileset','32x32.png')
im=Image.open(SHEET).convert('RGBA'); A=np.array(im)[:,:,3]
REG={
 'arvore':(19,12,22,16),'arvore_fruta':(19,16,22,20),
 'poste':(7,14,10,17),'banco':(4,15,7,17),'cardapio':(3,15,4,17),'placa_padaria':(3,14,6,15),
 'vitrine_arco':(0,14,3,16),'vitrine':(0,16,3,19),'jardineira':(3,17,6,18),'cerca_viva':(3,18,6,19),
 'caixa_vazia':(6,18,7,19),'caixa_bonecos':(7,18,8,19),'caixa_potes':(8,18,9,19),'caixa_pao':(9,18,10,19),'caixa_cenoura':(10,18,11,19),
 'sacos':(5,19,6,21),'saco':(5,21,6,22),'caixotes':(6,19,7,21),'caixa_mirtilo':(7,19,8,20),'barril':(8,19,9,21),'caixa_flores':(9,19,10,20),
 'caixa_frutas':(7,20,8,21),'caixa_tomate':(9,20,10,21),'caixa_uva':(6,21,7,22),'caixa_couve':(7,21,8,22),'caixa_grao':(8,21,9,22),'caixa_batata':(9,21,10,22),
 'estatua1':(10,20,11,22),'estatua2':(11,20,12,22),'varal':(12,20,15,21),'varal2':(13,21,14,22),
 'lixeira':(11,4,12,5),'lixeira2':(12,4,13,5),'cano':(8,4,9,7),'cano2':(9,4,10,6),
 'porta_toldo_verde':(5,7,7,10),'porta_toldo_azul':(5,10,7,13),'porta_verde':(7,7,10,10),'porta_vidro_verde':(10,7,13,10),
 'porta_azul':(7,10,10,13),'porta_vidro_azul':(10,10,13,13),'porta_pequena':(1,11,5,13),
 'janela_esc_verde':(0,7,1,8),'janela_verde':(0,8,1,9),'janela_esc_azul':(0,9,1,10),'janela_azul':(0,10,1,11),
 'janela_alta_verde':(1,7,2,9),'janela_alta_azul':(1,9,2,11),'janelinha_verde':(2,8,3,9),'janelinha_azul':(2,10,3,11),
 'janela_alta_clara_verde':(3,7,4,9),'janela_alta_clara_azul':(3,9,4,11),
 'toldo':(4,7,5,8),
 'chafariz_seco':(1,22,4,25),'chafariz':(4,22,7,25),
 'barraca_vermelha':(13,23,16,28),'barraca_azul':(16,23,19,28),
 'bandeira_azul':(19,23,20,25),'bandeira_verde':(20,23,21,25),'bandeira_sol_azul':(19,25,20,27),'bandeira_sol_verde':(20,25,21,27),
 'muro_bege':(2,29,5,31),'pilar':(5,28,6,32),'janela_estreita':(6,28,7,31),'arco':(2,31,5,34),'portao':(6,31,9,34),
 'piscina':(1,35,6,40),'praca':(10,14,15,19),'canteiro_cruz':(15,18,20,24),'canteiro':(16,13,19,17),
 'escada':(10,13,13,14),'grade_verde':(5,0,8,3),'grade_azul':(8,0,11,3),
 'flores_verm':(15,11,16,12),'flores_rosa':(16,11,17,12),'flores_amarelas':(17,11,18,12),'arbusto':(16,12,17,13),
}
from scipy import ndimage
def tight_rect(c0,r0,c1,r1,solo=False):
    sub=A[r0*32:r1*32,c0*32:c1*32]
    if not solo:
        ys,xs=np.nonzero(sub>=128)
        return (c0*32+int(xs.min()), r0*32+int(ys.min()), int(xs.max()-xs.min()+1), int(ys.max()-ys.min()+1))
    lab,n=ndimage.label((sub>=128) if solo else (sub>0),structure=np.ones((3,3)))
    if n==0: raise ValueError((c0,r0))
    sizes=ndimage.sum(np.ones_like(lab),lab,range(1,n+1))
    big=int(np.argmax(sizes))+1
    sl=ndimage.find_objects(lab)
    y0,y1,x0,x1=sl[big-1][0].start,sl[big-1][0].stop,sl[big-1][1].start,sl[big-1][1].stop
    keep=np.zeros_like(sub,bool)
    for k,s in enumerate(sl,1):
        if s is None: continue
        inside = s[0].start>=y0 and s[0].stop<=y1 and s[1].start>=x0 and s[1].stop<=x1
        near = sizes[k-1] >= 0.15*sizes[big-1]
        if k==big or (not solo and (inside or near)): keep|=lab==k
    ys,xs=np.nonzero(keep & (sub>=128))
    return (c0*32+int(xs.min()), r0*32+int(ys.min()), int(xs.max()-xs.min()+1), int(ys.max()-ys.min()+1))
SOLO={'praca','canteiro_cruz','piscina','chafariz','chafariz_seco','canteiro'}
def tight(name): return tight_rect(*REG[name],solo=name in SOLO)
PIECES={k:tight(k) for k in REG}
if __name__=='__main__':
    for k,v in PIECES.items(): print(k,v)
    z=2; W,H=im.size
    bg=Image.new('RGBA',im.size,(40,40,40,255)); bg.alpha_composite(im); bg=bg.resize((W*z,H*z),Image.NEAREST)
    d=ImageDraw.Draw(bg)
    for k,(x,y,w,h) in PIECES.items():
        d.rectangle([x*z,y*z,(x+w)*z-1,(y+h)*z-1],outline=(255,255,0)); d.text((x*z+1,y*z+1),k[:10],fill=(255,60,60))
    bg.crop((0,0,W*z,H)).convert('RGB').save('/tmp/p0.png'); bg.crop((0,H,W*z,H*z)).convert('RGB').save('/tmp/p1.png')


/* Background_Haze::SetColor(int, int, int) */

void __thiscall Background_Haze::SetColor(Background_Haze *this,int param_1,int param_2,int param_3)

{
  bool bVar1;
  long lVar2;
  ulong uVar3;
  ulong uVar4;
  
  lVar2 = *(long *)(this + 0x1e0);
  *(float *)(this + 0x9c) = (float)param_1 / 255.0;
  *(float *)(this + 0xa0) = (float)param_2 / 255.0;
  *(float *)(this + 0xa4) = (float)param_3 / 255.0;
  if (*(long *)(this + 0x1e8) != lVar2) {
    uVar3 = 0;
    uVar4 = 1;
    do {
      Haze::Init((Haze *)(lVar2 + uVar3 * 0x38),this,true);
      lVar2 = *(long *)(this + 0x1e0);
      bVar1 = uVar4 < (ulong)((*(long *)(this + 0x1e8) - lVar2 >> 3) * 0x6db6db6db6db6db7);
      uVar3 = uVar4;
      uVar4 = (ulong)((int)uVar4 + 1);
    } while (bVar1);
  }
  return;
}


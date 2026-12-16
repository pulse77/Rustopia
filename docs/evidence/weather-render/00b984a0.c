
/* Background_Pagoda::Update() */

void __thiscall Background_Pagoda::Update(Background_Pagoda *this)

{
  long lVar1;
  long lVar2;
  long lVar3;
  int iVar4;
  float fVar5;
  
  lVar2 = GetBaseApp();
  iVar4 = *(int *)(lVar2 + 0x308);
  lVar3 = *(long *)(this + 0x1e8);
  lVar2 = -0x15e0;
  do {
    lVar1 = lVar3 + lVar2;
    if (*(uint *)(lVar1 + 0x15e0) < 8) {
      fVar5 = *(float *)(lVar1 + 0x15ec) + ((float)iVar4 / 1000.0) * *(float *)(lVar1 + 0x15f4);
      if (360.0 <= fVar5) {
        fVar5 = fVar5 + -360.0;
      }
      *(float *)(lVar1 + 0x15ec) = fVar5;
      if (fVar5 < 0.0) {
        *(undefined4 *)(lVar1 + 0x15ec) = 0;
      }
    }
    lVar2 = lVar2 + 0x1c;
  } while (lVar2 != 0);
  return;
}


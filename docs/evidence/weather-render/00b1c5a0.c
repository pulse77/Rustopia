/* Background_Warp::Update() */

void __thiscall Background_Warp::Update(Background_Warp *this)

{
  WarpStar *this_00;
  long lVar1;
  long lVar2;
  int iVar3;
  float fVar4;
  float fVar5;

  lVar1 = GetBaseApp();
  iVar3 = *(int *)(lVar1 + 0x308);
  lVar1 = 0;
  lVar2 = 200;
  do {
    this_00 = (WarpStar *)(*(long *)(this + 0x170) + lVar1);
    fVar4 = *(float *)(this_00 + 4);
    fVar5 = *(float *)(this_00 + 0x10) + ((float)iVar3 / 1000.0) * *(float *)(this_00 + 0x18);
    if (360.0 <= fVar5) {
      fVar5 = fVar5 + -360.0;
    }
    if (fVar5 <= 0.0) {
      fVar5 = 0.0;
    }
    *(float *)(this_00 + 4) = *(float *)(this_00 + 0xc) + fVar4;
    *(float *)(this_00 + 0x10) = fVar5;
    if (*(float *)(this_00 + 0xc) + fVar4 < -100.0) {
      WarpStar::Init(this_00,false);
    }
    lVar1 = lVar1 + 0x20;
    lVar2 = lVar2 + -1;
  } while (lVar2 != 0);
  return;
}

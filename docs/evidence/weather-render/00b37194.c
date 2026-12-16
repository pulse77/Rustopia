/* Background_Wolf::Update() */

void __thiscall Background_Wolf::Update(Background_Wolf *this)

{
  long lVar1;
  bool bVar2;
  long lVar3;
  long lVar4;
  ulong uVar5;
  ulong uVar6;
  float fVar7;
  float fVar8;

  lVar3 = GetBaseApp();
  lVar4 = *(long *)(this + 0x270);
  fVar8 = (float)*(int *)(lVar3 + 0x308) / 1000.0;
  lVar3 = -0x15e0;
  do {
    lVar1 = lVar4 + lVar3;
    if (*(uint *)(lVar1 + 0x15e0) < 8) {
      fVar7 = *(float *)(lVar1 + 0x15ec) + fVar8 * *(float *)(lVar1 + 0x15f4);
      if (360.0 <= fVar7) {
        fVar7 = fVar7 + -360.0;
      }
      *(float *)(lVar1 + 0x15ec) = fVar7;
      if (fVar7 < 0.0) {
        *(undefined4 *)(lVar1 + 0x15ec) = 0;
      }
    }
    else if (*(uint *)(lVar1 + 0x15e0) == 0xffffffff) {
      lVar1 = lVar4 + lVar3;
      *(float *)(lVar1 + 0x15ec) = *(float *)(lVar1 + 0x15ec) - fVar8;
    }
    lVar3 = lVar3 + 0x1c;
  } while (lVar3 != 0);
  lVar3 = *(long *)(this + 0xa0);
  if (*(long *)(this + 0xa8) != lVar3) {
    uVar5 = 0;
    uVar6 = 1;
    do {
      WolfHead::Update((WolfHead *)(lVar3 + uVar5 * 0x18),fVar8);
      lVar3 = *(long *)(this + 0xa0);
      bVar2 = uVar6 < (ulong)((*(long *)(this + 0xa8) - lVar3 >> 3) * -0x5555555555555555);
      uVar5 = uVar6;
      uVar6 = (ulong)((int)uVar6 + 1);
    } while (bVar2);
  }
  return;
}

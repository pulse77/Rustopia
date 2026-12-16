/* Background_Mars::Update() */

void __thiscall Background_Mars::Update(Background_Mars *this)

{
  long lVar1;
  int iVar2;
  long lVar3;
  long lVar4;
  int iVar5;
  int iVar6;
  float fVar7;

  lVar3 = GetBaseApp();
  iVar6 = *(int *)(lVar3 + 0x308);
                    /* catch() { ... } // from try @ 00b00ff8 with catch @ 00b02a14 */
  lVar4 = *(long *)(this + 0x1e8);
  lVar3 = -0x15e0;
  do {
                    /* catch() { ... } // from try @ 00b010f4 with catch @ 00b02a4c */
    lVar1 = lVar4 + lVar3;
    lVar3 = lVar3 + 0x1c;
    iVar5 = (int)(*(float *)(lVar1 + 0x15f0) * 255.0);
    fVar7 = *(float *)(lVar1 + 0x15ec) + ((float)iVar6 / 1000.0) * *(float *)(lVar1 + 0x15f4);
    iVar2 = 0xff;
    if (iVar5 < 0x100) {
      iVar2 = iVar5;
    }
    if (360.0 <= fVar7) {
      fVar7 = fVar7 + -360.0;
    }
                    /* catch() { ... } // from try @ 00b009e8 with catch @ 00b02a84 */
    if (fVar7 <= 0.0) {
      fVar7 = 0.0;
    }
    *(int *)(lVar1 + 0x15f8) = iVar2 + -0x7f7f0100;
    *(float *)(lVar1 + 0x15ec) = fVar7;
  } while (lVar3 != 0);
  return;
}

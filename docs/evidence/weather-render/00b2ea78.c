/* WARNING: Removing unreachable block (ram,0x00b2ecf4) */
/* Background_Autumn::Update() */

void __thiscall Background_Autumn::Update(Background_Autumn *this)

{
  Background_Autumn *pBVar1;
  undefined4 uVar2;
  long lVar3;
  long lVar4;
  float *pfVar5;
  long lVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  undefined4 uVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  float local_b4;
  float local_ac;
  float local_a8;
  float local_a0;
  float local_98;
  float local_90;

  GetCamera();
  WorldCamera::GetViewableWorldRect();
  fVar7 = 512.0 / (local_90 - local_98);
  if (fVar7 <= 1.0) {
    fVar7 = 1.0;
  }
  *(float *)(this + 0x388) = fVar7;
  lVar3 = GetBaseApp();
  fVar7 = *(float *)(this + 0x37c);
  fVar11 = *(float *)(this + 0x388);
  fVar12 = *(float *)(this + 0x380);
  fVar13 = (float)*(int *)(lVar3 + 0x308) / 1000.0;
  GetScreenRect();
  GetScreenRect();
  lVar3 = 0;
  lVar6 = 0x26c;
  do {
    pBVar1 = this + lVar6;
    lVar4 = *(long *)(this + 0x250);
    fVar8 = *(float *)pBVar1 - fVar13;
    *(float *)pBVar1 = fVar8;
    lVar4 = lVar4 + lVar3;
    fVar9 = (float)LerpFloat(0.0,45.0,fVar8 / *(float *)(lVar4 + 0x2d0));
    fVar8 = -fVar9;
    if (0.0 <= *(float *)(lVar4 + 0xb0) + *(float *)(lVar4 + 0xb4) * 0.0) {
      fVar8 = fVar9;
    }
    uVar10 = LerpFloat(*(float *)(pBVar1 + 0x80),fVar8,fVar13);
    *(undefined4 *)(lVar4 + 0x388) = uVar10;
    if (*(float *)pBVar1 <= 0.0) {
      uVar10 = RandomRangeFloat(1.0,1.5);
      *(undefined4 *)(this + lVar6) = uVar10;
                    /* catch() { ... } // from try @ 00b2e080 with catch @ 00b2ebe4 */
      *(float *)(lVar4 + 0xb0) = -*(float *)(lVar4 + 0xb0);
      *(undefined4 *)(lVar4 + 0xb4) = *(undefined4 *)(lVar4 + 0xb4);
                    /* catch() { ... } // from try @ 00b2e094 with catch @ 00b2ebec */
      uVar2 = *(undefined4 *)(this + lVar6);
      uVar10 = *(undefined4 *)(lVar4 + 0x388);
      *(undefined4 *)(lVar4 + 0x310) = 0;
      *(undefined4 *)(lVar4 + 0x2d0) = uVar2;
    }
    lVar3 = lVar3 + 0x428;
    lVar4 = lVar6 + 4;
    *(undefined4 *)(this + lVar6 + 0x80) = uVar10;
    lVar6 = lVar4;
  } while (lVar4 != 0x2ec);
  fVar7 = (fVar7 * fVar11 - fVar7) * 0.5;
  fVar11 = (fVar11 * fVar12 - fVar12) * 0.5;
  fVar12 = (local_a0 - local_a8) * 0.5;
  fVar13 = (local_ac - local_b4) * 0.5;
                    /* catch() { ... } // from try @ 00b2e2b4 with catch @ 00b2ec30
                       catch() { ... } // from try @ 00b2e6fc with catch @ 00b2ec30
                       catch() { ... } // from try @ 00b2e720 with catch @ 00b2ec30 */
  Background_Customizable::Update((Background_Customizable *)this);
                    /* catch() { ... } // from try @ 00b2e108 with catch @ 00b2ec38 */
  lVar3 = 0x20;
  pfVar5 = (float *)(*(long *)(this + 0x250) + 0x130);
  do {
                    /* catch() { ... } // from try @ 00b2e118 with catch @ 00b2ec40 */
    fVar8 = *(float *)(this + 0x388);
    lVar3 = lVar3 + -1;
    pfVar5[-0x4a] = fVar12 + (pfVar5[-0x4a] - fVar12) * fVar8;
    pfVar5[-0x49] = fVar13 + (pfVar5[-0x49] - fVar13) * fVar8;
    fVar8 = *(float *)(this + 900);
    fVar9 = *(float *)(this + 0x388);
    *pfVar5 = fVar8 * fVar9;
    pfVar5[1] = fVar8 * fVar9;
                    /* catch() { ... } // from try @ 00b2e154 with catch @ 00b2ec88 */
                    /* catch() { ... } // from try @ 00b2e168 with catch @ 00b2ec90 */
    pfVar5[0x40] = *(float *)(this + 0x36c) - fVar7;
    pfVar5[0x41] = fVar7 + *(float *)(this + 0x370);
    pfVar5[0x42] = *(float *)(this + 0x378) - fVar11;
    pfVar5[0x43] = fVar11 + *(float *)(this + 0x374);
    pfVar5 = pfVar5 + 0x10a;
  } while (lVar3 != 0);
                    /* catch() { ... } // from try @ 00b2e244 with catch @ 00b2ecd8 */
  return;
}

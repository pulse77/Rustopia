/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Party::Render(CL_Vec2<float>, float) */

void Background_Party::Render(long *param_1)

{
  uint uVar1;
  int iVar2;
  long lVar3;
  long lVar4;
  GameLogicComponent *this;
  int iVar5;
  ulong uVar6;
  ulong uVar7;
  uint uVar8;
  float fVar9;
  int iVar10;
  float fVar11;
  int iVar12;
  float fVar13;
  int iVar14;
  CL_Rectf aCStack_a8 [16];
  CL_Rectf aCStack_98 [16];
  long local_88;

  lVar3 = ___stack_chk_guard;
                    /* try { // try from 00b21690 to 00c216bf has its CatchHandler @ 00b21690
                       catch() { ... } // from try @ 00b21690 with catch @ 00b21690
                       catch() { ... } // from try @ 00b216e4 with catch @ 00b21690
                       catch() { ... } // from try @ 00b2172c with catch @ 00b21690
                       catch() { ... } // from try @ 00b217b0 with catch @ 00b21690 */
  local_88 = ___stack_chk_guard;
  fVar9 = *(float *)(param_1 + 0x1c);
  fVar11 = *(float *)((long)param_1 + 0xe4);
  fVar13 = *(float *)(param_1 + 0x1d);
                    /* try { // try from 00b216c0 to 00c216d3 has its CatchHandler @ 00b21890 */
                    /* try { // try from 00b216d4 to 00c216e3 has its CatchHandler @ 00b21898 */
  GetScreenRect();
                    /* try { // try from 00b216e4 to 00c21707 has its CatchHandler @ 00b21690 */
  DrawFilledRect(aCStack_98,
                 (int)(fVar11 * 255.0) * 0x10000 + (int)(fVar9 * 255.0) * 0x100 +
                 (int)(fVar13 * 255.0) * 0x1000000 | 0xff);
  lVar4 = GetApp();
  if (0.1 <= *(float *)(lVar4 + 0x1108)) {
    this = (GameLogicComponent *)GetGameLogic();
    lVar4 = GameLogicComponent::GetTileMap(this);
                    /* try { // try from 00b21708 to 00c2171b has its CatchHandler @ 00b218dc */
    iVar10 = *(int *)(lVar4 + 8);
    iVar12 = *(int *)(lVar4 + 0xc);
    *(undefined4 *)(param_1 + 6) = 0;
    *(undefined4 *)((long)param_1 + 0x34) = 0;
                    /* try { // try from 00b2171c to 00c2172b has its CatchHandler @ 00b218e4 */
                    /* try { // try from 00b2172c to 00c2179f has its CatchHandler @ 00b21690 */
    *(float *)(param_1 + 7) = (float)iVar10 * 32.0;
    *(float *)((long)param_1 + 0x3c) = (float)iVar12 * 32.0;
    lVar4 = GetCamera();
    fVar9 = *(float *)(lVar4 + 0x34);
    iVar12 = *(int *)((long)param_1 + 0x9c);
    iVar10 = (int)(*(float *)(lVar4 + 0x30) / (float)iVar12) + 2;
    *(int *)(param_1 + 0x20) = iVar10;
    *(int *)((long)param_1 + 0x104) = iVar10;
    iVar10 = (int)(fVar9 / (float)iVar10) + 1;
    *(int *)(param_1 + 0x1f) = iVar12;
    *(int *)((long)param_1 + 0xfc) = iVar10;
    if (param_1[0x22] - param_1[0x21] >> 2 != (long)(iVar10 * iVar12)) {
      (**(code **)(*param_1 + 0x18))(param_1,1);
      iVar10 = *(int *)((long)param_1 + 0xfc);
    }
    if (0 < iVar10) {
                    /* try { // try from 00b217a0 to 00c217af has its CatchHandler @ 00b2191c */
      uVar6 = (ulong)*(uint *)(param_1 + 0x1f);
      uVar7 = (ulong)*(uint *)((long)param_1 + 0xfc);
      iVar10 = 0;
                    /* try { // try from 00b217b0 to 00c21977 has its CatchHandler @ 00b21690 */
      do {
        if (0 < (int)uVar6) {
          iVar12 = 0;
          do {
            iVar5 = (int)uVar6;
            uVar1 = iVar12 + iVar10 * iVar5;
            lVar4 = param_1[0x20];
            uVar6 = -(ulong)(uVar1 >> 0x1f) & 0xfffffffc00000000 | (ulong)uVar1 << 2;
            iVar2 = 0;
            if (iVar5 != 0) {
              iVar2 = 1000 / iVar5;
            }
            uVar8 = (uint)(*(float *)(param_1[0x24] + uVar6) * 255.0);
            iVar5 = *(int *)(param_1[0x21] + uVar6);
            uVar1 = 0xff;
            if (uVar8 < 0x100) {
              uVar1 = uVar8;
            }
            uVar8 = 1;
            if (uVar1 != 0) {
              uVar8 = uVar1;
            }
            fVar9 = (float)SinPulseByCustomTimerMS
                                     (iVar2 * iVar12 + 2000,(int)*(float *)(param_1 + 0x1a));
            fVar11 = *(float *)(param_1 + 0x17);
            iVar14 = *(int *)((long)param_1 + 0x104);
            iVar2 = 0;
            if (*(int *)((long)param_1 + 0xfc) != 0) {
              iVar2 = 800 / *(int *)((long)param_1 + 0xfc);
            }
            fVar13 = (float)SinPulseByCustomTimerMS
                                      (iVar2 * iVar10 + 0x708,(int)*(float *)(param_1 + 0x1a));
            DrawFilledRect((float)iVar12 * (float)(int)lVar4 + fVar9 * fVar11,
                           (float)iVar10 * (float)iVar14 + fVar13 * *(float *)((long)param_1 + 0xbc)
                           ,(float)(int)param_1[0x20],(float)*(int *)((long)param_1 + 0x104),
                           uVar8 + iVar5);
            uVar6 = param_1[0x1f];
            iVar12 = iVar12 + 1;
          } while (iVar12 < (int)uVar6);
                    /* catch() { ... } // from try @ 00b216c0 with catch @ 00b21890 */
          uVar7 = uVar6 >> 0x20;
        }
        iVar10 = iVar10 + 1;
                    /* catch() { ... } // from try @ 00b216d4 with catch @ 00b21898 */
      } while (iVar10 < (int)uVar7);
    }
    if (0 < (int)(*(float *)((long)param_1 + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_a8,(int)(*(float *)((long)param_1 + 0x1c) * 255.0) - 0x100);
      lVar4 = GetBaseApp();
                    /* catch() { ... } // from try @ 00b21708 with catch @ 00b218dc */
                    /* catch() { ... } // from try @ 00b2171c with catch @ 00b218e4 */
      *(float *)((long)param_1 + 0x1c) =
           *(float *)((long)param_1 + 0x1c) + (float)*(int *)(lVar4 + 0x308) / -1000.0;
    }
  }
  if (lVar3 == local_88) {
                    /* catch() { ... } // from try @ 00b217a0 with catch @ 00b2191c */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

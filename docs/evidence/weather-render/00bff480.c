
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Mascot::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Mascot::Render(undefined8 param_1,Background_Mascot *this,undefined4 *param_3)

{
  uint uVar1;
  long lVar2;
  long lVar3;
  ItemInfoManager *pIVar4;
  long lVar5;
  uint uVar6;
  undefined8 uVar7;
  long lVar8;
  ulong uVar9;
  float fVar10;
  float fVar11;
  undefined4 local_b8;
  undefined4 local_b4;
  undefined4 local_b0;
  undefined4 local_ac;
  undefined4 local_a8;
  undefined4 local_a4;
  undefined4 local_a0;
  undefined4 local_9c;
  CL_Rectf aCStack_98 [16];
  long local_88;
  
  lVar2 = ___stack_chk_guard;
                    /* try { // try from 00bff4a4 to 00cff4ab has its CatchHandler @ 00bffa58 */
                    /* try { // try from 00bff4ac to 00cff4bf has its CatchHandler @ 00bffc1c */
  local_88 = ___stack_chk_guard;
                    /* try { // try from 00bff4c0 to 00cff4cf has its CatchHandler @ 00bffc24 */
  lVar3 = GetBaseApp();
                    /* try { // try from 00bff4d4 to 00cff4df has its CatchHandler @ 00bffc2c */
  fVar10 = *(float *)(this + 0x284) + ((float)*(int *)(lVar3 + 0x308) / 1000.0) * 0.1;
  *(float *)(this + 0x284) = fVar10;
  if (1.0 <= fVar10) {
    *(undefined4 *)(this + 0x284) = 0;
    uVar7 = *(undefined8 *)(this + 0x280);
                    /* try { // try from 00bff50c to 00cff53f has its CatchHandler @ 00bffa58 */
    *(undefined4 *)(this + 0x280) = *(undefined4 *)(this + 0x27c);
    fVar10 = (float)((ulong)uVar7 >> 0x20);
    *(int *)(this + 0x27c) = (int)uVar7;
  }
  if (fVar10 < 0.0) {
    fVar10 = 0.0;
    *(undefined4 *)(this + 0x284) = 0;
  }
  uVar1 = *(uint *)(this + 0x27c);
  uVar6 = *(uint *)(this + 0x280);
  fVar11 = 1.0 - fVar10;
                    /* try { // try from 00bff544 to 00cff557 has its CatchHandler @ 00bffc74 */
                    /* try { // try from 00bff558 to 00cff56b has its CatchHandler @ 00bffc7c */
                    /* try { // try from 00bff56c to 00cff57f has its CatchHandler @ 00bffc84 */
                    /* try { // try from 00bff580 to 00cff587 has its CatchHandler @ 00bffc8c */
                    /* try { // try from 00bff588 to 00cff59b has its CatchHandler @ 00bffc94 */
  GetScreenRect();
                    /* try { // try from 00bff59c to 00cff5ab has its CatchHandler @ 00bffc9c */
                    /* try { // try from 00bff5b0 to 00cff5c7 has its CatchHandler @ 00bffca4 */
  DrawFilledRect(aCStack_98,
                 (int)(fVar11 * (float)(uVar1 >> 0x10 & 0xff) +
                      fVar10 * (float)(uVar6 >> 0x10 & 0xff)) * 0x10000 +
                 (int)((float)(uVar1 >> 0x18) * fVar11 + fVar10 * (float)(uVar6 >> 0x18)) *
                 0x1000000 +
                 (int)(fVar11 * (float)(uVar1 >> 8 & 0xff) + fVar10 * (float)(uVar6 >> 8 & 0xff)) *
                 0x100 | 0xff);
  if (0.1 < (float)param_1) {
    lVar3 = GetCamera();
    fVar10 = 2.0 / *(float *)(lVar3 + 0x20);
    if (1.0 < fVar10) {
      fVar10 = 1.0;
    }
    uVar6 = (uint)((float)param_1 * 100.0 * fVar10);
    uVar1 = *(uint *)(this + 0x2a4);
    if (uVar6 <= *(uint *)(this + 0x2a4)) {
      uVar1 = uVar6;
    }
    pIVar4 = (ItemInfoManager *)GetItemInfoManager();
    lVar3 = ItemInfoManager::GetItemByIDSafe(pIVar4,*(int *)(this + 0x270));
    pIVar4 = (ItemInfoManager *)GetItemInfoManager();
    lVar5 = ItemInfoManager::GetItemByIDSafe(pIVar4,*(int *)(this + 0x26c));
    if ((lVar3 == 0) || (lVar5 == 0)) {
      if ((lVar5 != 0) && (uVar1 != 0)) {
        lVar3 = 0;
        uVar9 = 0;
        do {
          local_b0 = *param_3;
          local_ac = param_3[1];
          RenderItem(*(undefined4 *)(this + 0x28),*(undefined4 *)(this + 0x28),lVar5,
                     *(long *)(this + 0x2b0) + lVar3,&local_b0);
          uVar9 = uVar9 + 1;
          lVar3 = lVar3 + 0x20;
        } while (uVar9 < uVar1);
      }
    }
    else if (uVar1 != 0) {
                    /* try { // try from 00bff620 to 00cff62b has its CatchHandler @ 00bffa58 */
      lVar8 = 0;
      uVar9 = 0;
      do {
                    /* try { // try from 00bff62c to 00cfffcf has its CatchHandler @ 00bff24c */
        local_a0 = *param_3;
        local_9c = param_3[1];
        RenderItem(*(undefined4 *)(this + 0x28),*(undefined4 *)(this + 0x28),lVar3,
                   *(long *)(this + 0x2b0) + lVar8,&local_a0);
        local_a8 = *param_3;
        local_a4 = param_3[1];
        RenderItem(*(undefined4 *)(this + 0x28),*(undefined4 *)(this + 0x2a8),lVar5,
                   *(long *)(this + 0x2b0) + lVar8,&local_a8);
        uVar9 = uVar9 + 1;
        lVar8 = lVar8 + 0x20;
      } while (uVar9 < uVar1);
    }
    local_b8 = *param_3;
    local_b4 = param_3[1];
    Background_Customizable::RenderBackgroundObjects(param_1,this,&local_b8);
  }
  if (lVar2 == local_88) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}


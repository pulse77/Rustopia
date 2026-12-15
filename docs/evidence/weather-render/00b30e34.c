/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Pineapple::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Pineapple::Render(float param_1,Background_Pineapple *this,undefined4 *param_3)

{
  uint uVar1;
  undefined4 uVar2;
  long lVar3;
  ItemInfoManager *this_00;
  undefined8 uVar4;
  CL_Rectf *pCVar5;
  TileSheetManager *this_01;
  long lVar6;
  uint uVar7;
  undefined8 uVar8;
  int iVar9;
  long lVar10;
  float fVar11;
  float fVar12;
  CL_Rectf aCStack_a0 [16];
  undefined4 local_90;
  undefined4 local_8c;
  CL_Rectf aCStack_88 [16];
  CL_Rectf aCStack_78 [16];
  long local_68;

  lVar3 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  this_00 = (ItemInfoManager *)GetItemInfoManager();
  uVar4 = ItemInfoManager::GetItemByIDSafe(this_00,*(int *)(this + 0x9c));
  if (this[0xa1] == (Background_Pineapple)0x0) {
    lVar6 = GetBaseApp();
                    /* try { // try from 00b30eb4 to 00c30ec7 has its CatchHandler @ 00b31dec */
                    /* try { // try from 00b30ec8 to 00c30f17 has its CatchHandler @ 00b31a14 */
    fVar11 = *(float *)(this + 0xb4) + ((float)*(int *)(lVar6 + 0x308) / 1000.0) * 0.1;
    *(float *)(this + 0xb4) = fVar11;
    if (1.0 <= fVar11) {
      *(undefined4 *)(this + 0xb4) = 0;
      uVar2 = *(undefined4 *)(this + 0xac);
      uVar8 = *(undefined8 *)(this + 0xb0);
      *(int *)(this + 0xac) = (int)uVar8;
      *(undefined4 *)(this + 0xb0) = uVar2;
      fVar11 = (float)((ulong)uVar8 >> 0x20);
    }
    if (fVar11 < 0.0) {
      fVar11 = 0.0;
      *(undefined4 *)(this + 0xb4) = 0;
    }
    uVar7 = *(uint *)(this + 0xac);
    uVar1 = *(uint *)(this + 0xb0);
    fVar12 = 1.0 - fVar11;
                    /* try { // try from 00b30f40 to 00c30f53 has its CatchHandler @ 00b31df4 */
                    /* try { // try from 00b30f54 to 00c30f77 has its CatchHandler @ 00b316b8 */
    GetScreenRect();
                    /* try { // try from 00b30f78 to 00c30f8b has its CatchHandler @ 00b31dfc */
    uVar7 = (int)(fVar12 * (float)(uVar7 >> 0x10 & 0xff) + fVar11 * (float)(uVar1 >> 0x10 & 0xff)) *
            0x10000 + (int)((float)(uVar7 >> 0x18) * fVar12 + fVar11 * (float)(uVar1 >> 0x18)) *
                      0x1000000 +
            (int)(fVar12 * (float)(uVar7 >> 8 & 0xff) + fVar11 * (float)(uVar1 >> 8 & 0xff)) * 0x100
            | 0xff;
    pCVar5 = aCStack_88;
  }
  else {
                    /* try { // try from 00b30e8c to 00c30e9b has its CatchHandler @ 00b316b0 */
    GetScreenRect();
    pCVar5 = aCStack_78;
    uVar7 = 0xf2a45aff;
  }
  DrawFilledRect(pCVar5,uVar7);
  if (0.1 < param_1) {
    this_01 = (TileSheetManager *)GetTileSheetManager();
    TileSheetManager::GetTileSheetByID(this_01,(ushort)*(undefined4 *)(this + 0x9c),true);
    lVar6 = GetCamera();
                    /* try { // try from 00b30fb4 to 00c30fbf has its CatchHandler @ 00b31f30 */
    fVar11 = 2.0 / *(float *)(lVar6 + 0x20);
    if (1.0 < fVar11) {
      fVar11 = 1.0;
    }
    iVar9 = (int)(param_1 * 100.0 * fVar11);
    if (0 < iVar9) {
      lVar10 = 0;
      do {
        local_90 = *param_3;
                    /* try { // try from 00b30fec to 00c3101b has its CatchHandler @ 00b31f24 */
        local_8c = param_3[1];
                    /* WARNING: Load size is inaccurate */
        lVar6 = RenderItem(*(Background_Pineapple **)(this + 0x28),lVar6,uVar4,
                           *(long *)(this + 200) + lVar10,&local_90);
        lVar10 = lVar10 + 0x20;
        iVar9 = iVar9 + -1;
      } while (iVar9 != 0);
    }
                    /* try { // try from 00b3101c to 00c31cd7 has its CatchHandler @ 00b30534 */
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_a0,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar6 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar6 + 0x308) / -1000.0;
    }
  }
  if (lVar3 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

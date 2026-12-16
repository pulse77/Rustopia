/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Harvest::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Harvest::Render(float param_1,Background_Harvest *this,undefined4 *param_3)

{
  long lVar1;
  long lVar2;
  CL_Rectf aCStack_78 [16];
  undefined4 local_68;
  undefined4 local_64;
  undefined4 local_60;
  undefined4 local_5c;
  float local_58;
  float fStack_54;
  float local_50;
  float fStack_4c;
  long local_48;

  lVar1 = ___stack_chk_guard;
                    /* try { // try from 00b015fc to 00c0160f has its CatchHandler @ 00b03440 */
  local_48 = ___stack_chk_guard;
                    /* try { // try from 00b01610 to 00c01647 has its CatchHandler @ 00b02c7c */
  local_50 = *(float *)(this + 0x20) * 0.03125;
  fStack_4c = *(float *)(this + 0x24) / 28.0;
  Surface::BlitScaled(0,0xc1200000,0,this + 0xa0,&local_50,0,0xffffffff,0);
  if (0.1 < param_1) {
                    /* try { // try from 00b01658 to 00c0169b has its CatchHandler @ 00b0291c */
    local_58 = (*(float *)(this + 0x20) * 0.00390625) / 2.5;
    fStack_54 = local_58;
    Surface::BlitScaled(*(float *)(this + 0x20),*(float *)(this + 0x24) * 0.15,0,this + 0x100,
                        &local_58,3,0xffffffff,0);
    local_60 = *param_3;
                    /* try { // try from 00b0169c to 00c016af has its CatchHandler @ 00b03444 */
    local_5c = param_3[1];
                    /* try { // try from 00b016b0 to 00c016bb has its CatchHandler @ 00b03448 */
    DrawFence(this,0,&local_60);
    local_68 = *param_3;
                    /* try { // try from 00b016cc to 00c016df has its CatchHandler @ 00b03480 */
    local_64 = param_3[1];
    DrawFence(this,1,&local_68);
                    /* try { // try from 00b016e0 to 00c016f3 has its CatchHandler @ 00b03484 */
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
                    /* try { // try from 00b016f4 to 00c01707 has its CatchHandler @ 00b0348c */
      GetScreenRect();
                    /* try { // try from 00b0170c to 00c01717 has its CatchHandler @ 00b03494 */
      DrawFilledRect(aCStack_78,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar2 = GetBaseApp();
                    /* try { // try from 00b01718 to 00c0172b has its CatchHandler @ 00b0349c */
                    /* try { // try from 00b0172c to 00c01737 has its CatchHandler @ 00b034a4 */
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar2 + 0x308) / -1000.0;
    }
  }
  if (lVar1 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

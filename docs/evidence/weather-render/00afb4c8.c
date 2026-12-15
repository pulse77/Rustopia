/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Sunset::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Sunset::Render(undefined8 param_1,Background_Sunset *this,undefined4 *param_3)

{
  long lVar1;
  long lVar2;
  float fVar3;
  float fVar4;
  CL_Rectf aCStack_a0 [16];
  undefined4 local_90;
  undefined4 local_8c;
  float local_88;
  float fStack_84;
  undefined8 local_80;
  float local_78;
  float fStack_74;
  float local_70;
  float fStack_6c;
  long local_68;

                    /* try { // try from 00afb4c8 to 00bfb4db has its CatchHandler @ 00afe858 */
  lVar1 = ___stack_chk_guard;
                    /* try { // try from 00afb4dc to 00bfb4ef has its CatchHandler @ 00afe860 */
                    /* try { // try from 00afb4f4 to 00bfb4fb has its CatchHandler @ 00afe870 */
                    /* try { // try from 00afb4fc to 00bfb50f has its CatchHandler @ 00afe880 */
  local_68 = ___stack_chk_guard;
                    /* try { // try from 00afb510 to 00bfb583 has its CatchHandler @ 00afdaa0 */
  fVar4 = *(float *)(this + 0x20);
  fVar3 = *(float *)(this + 0x24);
  local_70 = fVar4 * 0.03125;
  fStack_6c = fVar3 * 0.015625;
  Surface::BlitScaled(0,0,0,this + 0xa8,&local_70,0,0xffffffff,0);
  local_78 = (fVar4 / 161.0) / 3.0;
  fVar3 = fVar3 * 0.5;
  fStack_74 = (fVar4 / 159.0) * 0.25;
                    /* try { // try from 00afb5b4 to 00bfb5c7 has its CatchHandler @ 00afe918 */
  local_80 = 0;
  SurfaceAnim::BlitScaledAnim
            ((SurfaceAnim *)(fVar4 * 0.5),fVar3,0,this + 0x168,0,0,&local_78,1,0x3c3cffe6,&local_80,
             0,0,0,0);
                    /* try { // try from 00afb5cc to 00bfb5e7 has its CatchHandler @ 00afe168 */
  local_88 = fVar4 * 0.001953125;
                    /* try { // try from 00afb5e8 to 00bfb5fb has its CatchHandler @ 00afe928 */
  fStack_84 = local_88;
  Surface::BlitScaled((undefined4)(fVar4 * 0.5),fVar3 + local_88 * -4.0,0,this + 0x108,&local_88,5,
                      0xffffffff,0);
  local_90 = *param_3;
                    /* try { // try from 00afb624 to 00bfb62f has its CatchHandler @ 00afed48 */
  local_8c = param_3[1];
  (**(code **)(**(long **)(this + 0xa0) + 0x10))
            (param_1,0,0x3f800000,*(long **)(this + 0xa0),&local_90);
  if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
    GetScreenRect();
                    /* try { // try from 00afb65c to 00bfb68b has its CatchHandler @ 00afebb0 */
    DrawFilledRect(aCStack_a0,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
    lVar2 = GetBaseApp();
    *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar2 + 0x308) / -1000.0;
  }
                    /* try { // try from 00afb69c to 00bfb6cf has its CatchHandler @ 00afd64c */
  if (lVar1 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

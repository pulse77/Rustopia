
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Growch2::Render(CL_Vec2<float>) */

void Growch2::Render(long param_1)

{
  float fVar1;
  undefined4 uVar2;
  long lVar3;
  undefined8 uVar4;
  long lVar5;
  float fVar6;
  float fVar7;
  undefined8 uStack_e0;
  float local_d8;
  float local_d4;
  float local_d0;
  float fStack_cc;
  float local_c8;
  float fStack_c4;
  float local_c0;
  float fStack_bc;
  float local_b8;
  float fStack_b4;
  float local_b0;
  float fStack_ac;
  undefined4 local_a8;
  undefined4 uStack_a4;
  float local_a0;
  float fStack_9c;
  undefined8 local_98;
  float local_90;
  float fStack_8c;
  undefined4 local_88;
  float fStack_84;
  float local_80;
  float fStack_7c;
  long local_78;
  
  lVar3 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  uVar2 = *(undefined4 *)(param_1 + 0x1bc);
  fVar6 = *(float *)(param_1 + 0x1c0);
  if (-20.0 < *(float *)(param_1 + 0x1c4)) {
    fVar6 = fVar6 + (*(float *)(param_1 + 0x1c4) + 20.0) * -0.5;
  }
  uVar4 = GetCamera();
                    /* catch() { ... } // from try @ 00b0a764 with catch @ 00b0a838 */
  local_88 = uVar2;
  fStack_84 = fVar6;
                    /* catch() { ... } // from try @ 00b0a778 with catch @ 00b0a840 */
  WorldCamera::WorldToScreen(&local_80,uVar4,&local_88);
  lVar5 = GetCamera();
  fVar6 = *(float *)(lVar5 + 0x20);
  fVar1 = *(float *)(lVar5 + 0x24);
                    /* catch() { ... } // from try @ 00b0a954 with catch @ 00b0a8a8 */
  local_98 = 0;
  local_90 = fVar6;
  fStack_8c = fVar1;
  SurfaceAnim::BlitRotatedAnim
            (local_80 - fVar6 * 48.0,fStack_7c + fVar1 * (*(float *)(param_1 + 0x1cc) + 28.0),
             -*(float *)(param_1 + 0x1cc),param_1 + 0x60,0,0,&local_90,5,0xffffffff,&local_98,0,0,0)
  ;
                    /* try { // try from 00b0a8dc to 00c0a8ef has its CatchHandler @ 00b0aa7c */
                    /* try { // try from 00b0a8f0 to 00c0a8ff has its CatchHandler @ 00b0aa84 */
  local_a8 = 0;
  uStack_a4 = 0;
  local_a0 = fVar6;
  fStack_9c = fVar1;
  SurfaceAnim::BlitRotatedAnim
            (local_80 + fVar6 * 48.0,fStack_7c + fVar1 * (*(float *)(param_1 + 0x1d0) + 28.0),
             *(undefined4 *)(param_1 + 0x1cc),param_1 + 0x60,1,0,&local_a0,5,0xffffffff,&local_a8,0,
             0,0);
  local_b0 = fVar6;
  fStack_ac = fVar1;
                    /* try { // try from 00b0a91c to 00c0a92f has its CatchHandler @ 00b0aac8 */
  Surface::BlitScaled(local_80,fStack_7c,0,param_1,&local_b0,1,0xffffffff,0);
                    /* try { // try from 00b0a930 to 00c0a943 has its CatchHandler @ 00b0aad0 */
                    /* try { // try from 00b0a944 to 00c0a953 has its CatchHandler @ 00b0aad8 */
                    /* try { // try from 00b0a954 to 00c0ab87 has its CatchHandler @ 00b0a8a8 */
  fVar7 = fStack_7c + fVar1 * -13.0;
  local_c0 = fVar6 * -32.0;
  fStack_bc = fVar1 * -48.0;
  local_b8 = fVar6;
  fStack_b4 = fVar1;
  SurfaceAnim::BlitRotatedAnim
            (local_80 + fVar6 * -10.0,fVar7,*(undefined4 *)(param_1 + 0x1c4),param_1 + 0xd0,2,0,
             &local_b8,7,0xffffffff,&local_c0,0,0,0);
  local_d0 = fVar6 * 32.0;
  fStack_cc = fVar1 * -52.0;
  local_c8 = fVar6;
  fStack_c4 = fVar1;
  SurfaceAnim::BlitRotatedAnim
            (local_80 + fVar6 * 40.0,fVar7,-*(float *)(param_1 + 0x1c4),param_1 + 0xd0,3,0,&local_c8
             ,4,0xffffffff,&local_d0,0,0,0);
  uStack_e0 = 0;
  local_d8 = fVar6;
  local_d4 = fVar1;
  SurfaceAnim::BlitRotatedAnim
            (local_80 + fVar6 * 20.0,fStack_7c + fVar1 * (*(float *)(param_1 + 0x1dc) + -100.0),0,
             param_1 + 0x140,1,0,&local_d8,1,0xffffffff,&uStack_e0,0,0,0);
  if (lVar3 == local_78) {
                    /* catch() { ... } // from try @ 00b0a8dc with catch @ 00b0aa7c */
                    /* catch() { ... } // from try @ 00b0a8f0 with catch @ 00b0aa84 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}


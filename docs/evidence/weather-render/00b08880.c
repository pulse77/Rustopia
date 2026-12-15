
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Growch::Render(CL_Vec2<float>) */

void Growch::Render(long param_1)

{
  float fVar1;
  long lVar2;
  undefined8 uVar3;
  long lVar4;
  undefined8 uVar5;
  float fVar6;
  float fVar7;
  undefined8 uStack_f0;
  float local_e8;
  float local_e4;
  float local_e0;
  float fStack_dc;
  float local_d8;
  float local_d4;
  float local_d0;
  float fStack_cc;
  float local_c8;
  float fStack_c4;
  float local_c0;
  float fStack_bc;
  undefined8 local_b8;
  float local_b0;
  float fStack_ac;
  undefined8 local_a8;
  float local_a0;
  float fStack_9c;
  undefined4 local_98;
  float local_94;
  float local_90;
  float fStack_8c;
  long local_88;
  
  lVar2 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  uVar5 = *(undefined8 *)(param_1 + 0x1b8);
  fVar6 = *(float *)(param_1 + 0x1c8);
  if (*(float *)(param_1 + 0x1c8) <= *(float *)(param_1 + 0x1cc)) {
    fVar6 = *(float *)(param_1 + 0x1cc);
  }
  uVar3 = GetCamera();
  local_98 = (undefined4)uVar5;
  local_94 = (float)((ulong)uVar5 >> 0x20) - fVar6;
                    /* catch() { ... } // from try @ 00b08834 with catch @ 00b088f0 */
  WorldCamera::WorldToScreen(&local_90,uVar3,&local_98);
                    /* catch() { ... } // from try @ 00b08848 with catch @ 00b088f8 */
  lVar4 = GetCamera();
  fVar6 = *(float *)(lVar4 + 0x20);
  fVar1 = *(float *)(lVar4 + 0x24);
  local_a8 = 0;
  local_a0 = fVar6;
  fStack_9c = fVar1;
                    /* try { // try from 00b08960 to 00c08993 has its CatchHandler @ 00b08960
                       catch() { ... } // from try @ 00b08960 with catch @ 00b08960
                       catch() { ... } // from try @ 00b089b8 with catch @ 00b08960
                       catch() { ... } // from try @ 00b08a00 with catch @ 00b08960
                       catch() { ... } // from try @ 00b08aa0 with catch @ 00b08960
                       catch() { ... } // from try @ 00b08adc with catch @ 00b08960
                       catch() { ... } // from try @ 00b08b0c with catch @ 00b08960 */
  SurfaceAnim::BlitRotatedAnim
            (local_90 - fVar6 * 48.0,fStack_8c + fVar1 * (*(float *)(param_1 + 0x1c8) + 28.0),0,
             param_1 + 0x60,0,0,&local_a0,5,0xffffffff,&local_a8,0,0,0);
                    /* try { // try from 00b08994 to 00c089a7 has its CatchHandler @ 00b08cc8 */
                    /* try { // try from 00b089a8 to 00c089b7 has its CatchHandler @ 00b08ccc */
  local_b8 = 0;
  local_b0 = fVar6;
  fStack_ac = fVar1;
  SurfaceAnim::BlitRotatedAnim
            (local_90 + fVar6 * 48.0,fStack_8c + fVar1 * (*(float *)(param_1 + 0x1cc) + 28.0),0,
             param_1 + 0x60,1,0,&local_b0,5,0xffffffff,&local_b8,0,0,0);
                    /* try { // try from 00b089b8 to 00c089db has its CatchHandler @ 00b08960 */
  local_c0 = fVar6;
  fStack_bc = fVar1;
                    /* try { // try from 00b089dc to 00c089ef has its CatchHandler @ 00b08d10 */
  Surface::BlitScaled(local_90,fStack_8c,0,param_1,&local_c0,1,0xffffffff,0);
                    /* try { // try from 00b089f0 to 00c089ff has its CatchHandler @ 00b08d18 */
                    /* try { // try from 00b08a00 to 00c08a7f has its CatchHandler @ 00b08960 */
  fVar7 = fStack_8c + fVar1 * -93.0;
  local_d0 = fVar6 * -68.0;
  fStack_cc = fVar1 * 39.0;
  local_c8 = fVar6;
  fStack_c4 = fVar1;
  SurfaceAnim::BlitRotatedAnim
            (local_90 + fVar6 + fVar6,fVar7,*(undefined4 *)(param_1 + 0x1c0),param_1 + 0xd0,0,0,
             &local_c8,3,0xffffffff,&local_d0,0,0,0);
  local_e0 = fVar6 * 64.0;
  fStack_dc = fVar1 * 40.0;
                    /* try { // try from 00b08a80 to 00c08a8b has its CatchHandler @ 00b08d50 */
                    /* try { // try from 00b08a90 to 00c08a9f has its CatchHandler @ 00b08d58 */
  local_d8 = fVar6;
  local_d4 = fVar1;
                    /* try { // try from 00b08aa0 to 00c08acb has its CatchHandler @ 00b08960 */
  SurfaceAnim::BlitRotatedAnim
            (local_90 - (fVar6 + fVar6),fVar7,*(undefined4 *)(param_1 + 0x1c0),param_1 + 0xd0,1,0,
             &local_d8,0,0xffffffff,&local_e0,0,0,0);
                    /* try { // try from 00b08acc to 00c08adb has its CatchHandler @ 00b08da0 */
                    /* try { // try from 00b08adc to 00c08af7 has its CatchHandler @ 00b08960 */
                    /* try { // try from 00b08af8 to 00c08b0b has its CatchHandler @ 00b08dd8 */
  uStack_f0 = 0;
  local_e8 = fVar6;
  local_e4 = fVar1;
  SurfaceAnim::BlitRotatedAnim
            (local_90 + fVar6 * 20.0,fStack_8c + fVar1 * (*(float *)(param_1 + 0x1d8) + -100.0),0,
             param_1 + 0x140,0,0,&local_e8,1,0xffffffff,&uStack_f0,0,0,0);
                    /* try { // try from 00b08b0c to 00c08e7f has its CatchHandler @ 00b08960 */
  if (lVar2 == local_88) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}


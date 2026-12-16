
/* WARNING: Removing unreachable block (ram,0x00b1e884) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Jungle::RenderForeground(CL_Vec2<float>, float) */

void __thiscall
Background_Jungle::RenderForeground(float param_1,Background_Jungle *this,float *param_3)

{
  undefined4 uVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  int iVar5;
  BaseApp *this_00;
  App *this_01;
  int *piVar6;
  long lVar7;
  uint uVar8;
  long lVar9;
  long lVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  undefined4 local_e0;
  undefined4 local_dc;
  undefined8 local_d8;
  float local_d0;
  float local_cc;
  undefined1 auStack_c8 [8];
  long local_c0;
  float local_b8;
  float fStack_b4;
  float local_b0;
  float local_ac;
  float local_a8;
  float local_a4;
  long local_98;
  
                    /* try { // try from 00b1e534 to 00c1e547 has its CatchHandler @ 00b1f064 */
  lVar4 = ___stack_chk_guard;
                    /* try { // try from 00b1e548 to 00c1e55b has its CatchHandler @ 00b1f1cc */
                    /* try { // try from 00b1e56c to 00c1e577 has its CatchHandler @ 00b1f1d4 */
  local_98 = ___stack_chk_guard;
  if (0.1 < param_1) {
    GetScreenRect();
                    /* try { // try from 00b1e59c to 00c1e5cf has its CatchHandler @ 00b1f064 */
    fVar13 = (*(float *)(this + 0x20) / (float)*(int *)(*(long *)(this + 0xa8) + 0x28)) * 0.5;
    this_00 = (BaseApp *)GetApp();
    iVar5 = BaseApp::GetDeltaTick(this_00);
                    /* try { // try from 00b1e5d4 to 00c1e5e7 has its CatchHandler @ 00b1f2fc */
    uVar8 = 0;
    fVar11 = *(float *)(this + 0x2100) + (float)iVar5 * 0.001;
                    /* try { // try from 00b1e5e8 to 00c1e5fb has its CatchHandler @ 00b1f300 */
    *(float *)(this + 0x2100) = fVar11;
    while( true ) {
      iVar5 = *(int *)(*(long *)(this + 0xc0) + 0x28);
                    /* try { // try from 00b1e60c to 00c1e61f has its CatchHandler @ 00b1f308 */
      fVar12 = local_a8 - local_b0;
      if ((uVar8 & 1) == 0) {
        fVar11 = sinf(fVar11);
      }
      else {
                    /* try { // try from 00b1e62c to 00c1e637 has its CatchHandler @ 00b1f310 */
        fVar11 = cosf(fVar11 * 0.75);
      }
      local_b8 = fVar13 + fVar12 / (float)iVar5 + fVar11 * 0.075;
                    /* try { // try from 00b1e660 to 00c1e66b has its CatchHandler @ 00b1f318 */
      uVar1 = 0xc8c8c8af;
      if (uVar8 != 3) {
        uVar1 = 0xc8c8c832;
      }
      fStack_b4 = local_b8;
      Surface::BlitScaled(0,(float)(int)uVar8 * 0.25 * (local_a4 - local_ac) + 0.0,0,
                          *(undefined8 *)(this + 200),&local_b8,0,uVar1,0);
      if (uVar8 == 3) break;
      fVar11 = *(float *)(this + 0x2100);
      uVar8 = uVar8 + 1;
    }
    fVar11 = *(float *)(this + 0x1de8);
    this_01 = (App *)GetApp();
                    /* try { // try from 00b1e690 to 00c1e69b has its CatchHandler @ 00b1f064 */
                    /* try { // try from 00b1e69c to 00c1e6a3 has its CatchHandler @ 00b1f4ec */
    FUN_010edbf8(&local_c0,"zoomSave",auStack_c8);
    piVar6 = (int *)App::GetVar(this_01,(string *)&local_c0);
    if (*piVar6 == 0) {
      *piVar6 = 1;
      piVar6[4] = 0;
      if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
            **)(piVar6 + 10) !=
          (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
           *)0x0) {
        boost::
        signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
        ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                       **)(piVar6 + 10),(Variant *)piVar6);
      }
    }
    *(float *)(this + 0x20fc) =
         *(float *)(this + 0x20fc) +
         (*(float *)(this + 0x1dec) - *param_3) * (fVar11 + fVar13 * (float)piVar6[4] * 0.25);
    if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00b1e868 to 00c1e87b has its CatchHandler @ 00b1f338 */
      piVar6 = (int *)(local_c0 + -8);
      do {
        iVar5 = *piVar6;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar3) {
          *piVar6 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_c0 + -0x18));
      }
    }
    lVar7 = 0;
    lVar9 = 0xce0;
    lVar10 = 0x11e0;
    do {
      local_d0 = fVar13 * *(float *)(this + lVar10) * 0.5;
      local_cc = fVar13 * *(float *)(this + lVar10 + 4) * 0.5;
      local_d8 = 0;
                    /* try { // try from 00b1e7f0 to 00c1e7fb has its CatchHandler @ 00b1f318 */
      SurfaceAnim::BlitScaledAnim
                ((SurfaceAnim *)
                 (*(float *)(this + 0x20fc) + -1024.0 +
                 fVar13 * ((float)(int)lVar7 * 256.0 + *(float *)(this + lVar9 + 0xd00)) * 0.5),
                 *(float *)(this + lVar9) + (local_a4 - local_ac),0,
                 *(long *)(this + 0xb8) + (long)*(int *)(this + lVar7 * 4 + 0x8e0) * 0x70,0,0,
                 &local_d0,4,0xffffffff,&local_d8,this[lVar7 + 0x10e0],0,0,0);
      lVar7 = lVar7 + 1;
      lVar9 = lVar9 + 4;
      lVar10 = lVar10 + 8;
    } while (lVar7 != 0x100);
                    /* try { // try from 00b1e80c to 00c1e81f has its CatchHandler @ 00b1f320 */
    GetCamera();
    WorldCamera::GetCamWorldPos();
    *(undefined4 *)(this + 0x1dec) = local_e0;
    *(undefined4 *)(this + 0x1df0) = local_dc;
  }
                    /* try { // try from 00b1e82c to 00c1e83f has its CatchHandler @ 00b1f328 */
  if (lVar4 != local_98) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00b1e850 to 00c1e85b has its CatchHandler @ 00b1f330 */
  return;
}


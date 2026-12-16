
/* WARNING: Removing unreachable block (ram,0x00c07384) */
/* WARNING: Removing unreachable block (ram,0x00c073a4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_IceAge::PopulateAurora(float) */

void __thiscall Background_IceAge::PopulateAurora(Background_IceAge *this,float param_1)

{
  bool bVar1;
  char cVar2;
  long lVar3;
  SurfaceAnim *this_00;
  undefined8 uVar4;
  int *piVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  float fVar9;
  float fVar10;
  float local_938;
  float local_930;
  float local_924;
  float local_91c;
  undefined1 auStack_918 [8];
  long local_910;
  long local_908 [2];
  RenderObject aRStack_8f8 [1064];
  undefined8 local_4d0;
  float local_4c8;
  float local_4c4;
  int local_4c0;
  undefined1 local_4bc;
  undefined1 local_4bb;
  undefined4 local_4b8;
  undefined4 local_4b4;
  undefined4 local_4b0;
  undefined1 local_4a4;
  undefined1 local_4a3;
  undefined1 local_4a2;
  float local_3a0;
  float local_39c;
  undefined4 local_320;
  undefined4 local_31c;
  float local_2a0;
  float local_29c;
  undefined4 local_298;
  float local_294;
  undefined4 local_288;
  undefined4 local_284;
  undefined4 local_208;
  undefined4 local_204;
  undefined4 local_200;
  undefined4 local_1c0;
  undefined4 local_1bc;
  undefined4 local_1b8;
  float local_1b4;
  float local_1b0;
  undefined1 local_1ab;
  undefined4 local_148;
  undefined1 local_144;
  undefined1 local_134;
  undefined4 local_e0;
  undefined1 local_dc;
  float local_d8;
  undefined4 local_d4;
  undefined4 local_d0;
  undefined1 local_cc;
  undefined4 local_c8;
  long local_a8;
  
  lVar3 = ___stack_chk_guard;
                    /* try { // try from 00c07058 to 00d0708b has its CatchHandler @ 00c076b0 */
  local_a8 = ___stack_chk_guard;
                    /* try { // try from 00c07090 to 00d070a3 has its CatchHandler @ 00c079a8 */
  this_00 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(this_00);
                    /* try { // try from 00c070a4 to 00d070b7 has its CatchHandler @ 00c079b0 */
  *(SurfaceAnim **)(this + 0xc0) = this_00;
  *(undefined4 *)(this_00 + 0x38) = 2;
  uVar4 = GetApp();
                    /* try { // try from 00c070b8 to 00d070cb has its CatchHandler @ 00c079b8 */
  FUN_010edbf8(&local_910,"game/icebg_aora.rttex",auStack_918);
                    /* try { // try from 00c070cc to 00d070d3 has its CatchHandler @ 00c079c0 */
                    /* try { // try from 00c070d4 to 00d070e7 has its CatchHandler @ 00c079c8 */
  App::GetSmartFileName(local_908,uVar4,&local_910);
  Surface::LoadFile((Surface *)this_00,local_908,0);
                    /* try { // try from 00c070e8 to 00d070f7 has its CatchHandler @ 00c079d0 */
                    /* try { // try from 00c070fc to 00d07113 has its CatchHandler @ 00c079d8 */
  if ((undefined8 *)(local_908[0] + -0x18) != &DAT_016128d0) {
    piVar5 = (int *)(local_908[0] + -8);
    do {
      iVar6 = *piVar5;
      cVar2 = '\x01';
      bVar1 = (bool)ExclusiveMonitorPass(piVar5,0x10);
      if (bVar1) {
        *piVar5 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_908[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_910 + -0x18) != &DAT_016128d0) {
    piVar5 = (int *)(local_910 + -8);
    do {
      iVar6 = *piVar5;
      cVar2 = '\x01';
      bVar1 = (bool)ExclusiveMonitorPass(piVar5,0x10);
      if (bVar1) {
        *piVar5 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_910 + -0x18));
    }
  }
  iVar6 = 0;
  do {
    fVar10 = 0.45;
    if (iVar6 != 0) {
      fVar10 = 0.75;
    }
    iVar7 = 0x15f73;
    iVar8 = 0x1d;
    do {
                    /* try { // try from 00c0716c to 00d07177 has its CatchHandler @ 00c076b0 */
      Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_4d0);
      local_4d0 = *(undefined8 *)(this + 0xc0);
                    /* try { // try from 00c07178 to 00d07d83 has its CatchHandler @ 00c06c94 */
      GetScreenRect();
      local_298 = 0;
      local_2a0 = 0.0;
      local_294 = (local_91c - local_924) * 0.45;
      GetScreenRect();
      local_4bc = 0;
      local_29c = local_930 - local_938;
      local_4c8 = local_2a0 + (float)iVar6 * local_29c * 0.5 +
                  (float)iVar8 * ((local_29c * 0.5) / 30.0);
      fVar9 = (0.02 / param_1) * local_4c8;
      local_4c4 = fVar10 * local_294;
      local_4bb = 0;
      local_4a4 = 0;
      local_4a2 = 0;
      local_4a3 = 0;
      local_1b8 = 0;
      local_320 = 0;
      local_31c = 0;
      local_4b4 = 0;
      local_4b0 = 0;
      local_4b8 = 0;
      local_1ab = 1;
      local_208 = 1;
      local_204 = 1;
      local_288 = 0;
      local_284 = 0;
      local_1c0 = 0;
      local_200 = 0;
      local_1bc = 1;
      local_148 = 0;
      local_144 = 0;
      local_134 = 0;
      local_e0 = 2;
      local_4c0 = iVar7;
      local_3a0 = param_1;
      local_39c = param_1;
      if (iVar6 == 0) {
        fVar9 = sinf(fVar9);
      }
      else {
        fVar9 = cosf(fVar9);
      }
      local_dc = 1;
      local_d4 = 0x432a0000;
      local_1b4 = local_4c8;
      local_d0 = 0x433e0000;
      local_4c4 = local_4c4 + fVar9 * local_294 * 0.1;
      local_cc = 1;
      local_1b0 = local_4c4;
      local_d8 = (float)RandomRangeFloat(0.0,20.0);
      local_d8 = local_d8 + 170.0;
      local_c8 = 0x41200000;
      Background_Customizable::RenderObject::RenderObject(aRStack_8f8,(RenderObject *)&local_4d0);
      Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_8f8);
      Background_Customizable::RenderObject::~RenderObject(aRStack_8f8);
      Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_4d0);
      iVar7 = iVar7 + 1;
      bVar1 = 0 < iVar8;
      iVar8 = iVar8 + -1;
    } while (bVar1);
    iVar6 = iVar6 + 1;
  } while (iVar6 < 2);
  if (lVar3 != local_a8) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}


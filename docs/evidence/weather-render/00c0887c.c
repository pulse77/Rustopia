
/* WARNING: Removing unreachable block (ram,0x00c092c4) */
/* WARNING: Removing unreachable block (ram,0x00c09284) */
/* WARNING: Removing unreachable block (ram,0x00c09244) */
/* WARNING: Removing unreachable block (ram,0x00c09204) */
/* WARNING: Removing unreachable block (ram,0x00c09224) */
/* WARNING: Removing unreachable block (ram,0x00c09264) */
/* WARNING: Removing unreachable block (ram,0x00c092a4) */
/* WARNING: Removing unreachable block (ram,0x00c092e4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_FloatingIslands::SetupBottomLeftIsland(float) */

void __thiscall
Background_FloatingIslands::SetupBottomLeftIsland(Background_FloatingIslands *this,float param_1)

{
  vector<float,std::allocator<float>> *this_00;
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  SurfaceAnim *pSVar5;
  undefined8 uVar6;
  float *pfVar7;
  int *piVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  float local_22ec;
  float local_22e8;
  float local_22e0;
  float local_22d4;
  float local_22cc;
  undefined1 auStack_22c8 [8];
  long local_22c0;
  long local_22b8;
  float local_22ac;
  float local_22a8;
  float local_22a0;
  float local_2294;
  float local_228c;
  undefined1 auStack_2288 [8];
  long local_2280;
  long local_2278;
  float local_226c;
  float local_2268;
  float local_2260;
  float local_2254;
  float local_224c;
  undefined1 auStack_2248 [8];
  long local_2240;
  long local_2238;
  float local_222c;
  float local_2228;
  float local_2220;
  float local_2214;
  float local_220c;
  undefined1 auStack_2208 [8];
  long local_2200;
  long local_21f8 [2];
  RenderObject aRStack_21e8 [1064];
  RenderObject aRStack_1dc0 [1064];
  RenderObject aRStack_1998 [1064];
  RenderObject aRStack_1570 [1064];
  RenderObject aRStack_1148 [1064];
  RenderObject aRStack_d20 [1064];
  RenderObject aRStack_8f8 [1064];
  undefined8 local_4d0;
  float local_4c8;
  float local_4c4;
  undefined4 local_4c0;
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
  float local_298;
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
  long local_a8;
  
  lVar4 = ___stack_chk_guard;
  local_a8 = ___stack_chk_guard;
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 200) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_2200,"game/float_land4.rttex",auStack_2208);
  App::GetSmartFileName(local_21f8,uVar6,&local_2200);
  Surface::LoadFile((Surface *)pSVar5,local_21f8,0);
  if ((undefined8 *)(local_21f8[0] + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00c090ec to 00d090fb has its CatchHandler @ 00c094d8 */
    piVar8 = (int *)(local_21f8[0] + -8);
    do {
      iVar1 = *piVar8;
                    /* try { // try from 00c090fc to 00d0910b has its CatchHandler @ 00c094e0 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_21f8[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_2200 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_2200 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_2200 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_4d0);
  local_4d0 = *(undefined8 *)(this + 200);
  GetScreenRect();
  local_298 = 0.0;
  local_294 = local_220c - local_2214;
  fVar9 = param_1 * -128.0;
  local_2a0 = fVar9;
  GetScreenRect();
  fVar12 = param_1 * 128.0;
  local_4a3 = 0;
  local_29c = fVar12 + (local_2220 - local_2228);
  local_1b8 = 0;
  local_320 = 0;
  local_31c = 0;
  local_4b4 = 0;
  local_4b0 = 0;
  local_4b8 = 0x40a00000;
  local_134 = 0;
  local_e0 = 0;
  local_1ab = 1;
  fVar10 = local_298 + local_294 * 0.5;
  fVar11 = (local_29c - local_2a0) * 0.075 + local_2a0;
  local_4c0 = 500;
  local_208 = 1;
  local_204 = 1;
  local_288 = 0;
  local_284 = 0;
  local_1c0 = 0;
  local_200 = 0;
  local_4bb = 0;
  local_4a4 = 0;
  local_4a2 = 0;
  local_4bc = 1;
  local_1bc = 1;
  local_148 = 0;
  local_144 = 0;
  local_4c8 = fVar11;
  local_4c4 = fVar10;
  local_3a0 = param_1;
  local_39c = param_1;
  local_1b4 = fVar11;
  local_1b0 = fVar10;
  Background_Customizable::RenderObject::RenderObject(aRStack_8f8,(RenderObject *)&local_4d0);
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_8f8);
  Background_Customizable::RenderObject::~RenderObject(aRStack_8f8);
  local_222c = (float)RandomRangeFloat(0.0,6.2831855);
  pfVar7 = *(float **)(this + 0x278);
  this_00 = (vector<float,std::allocator<float>> *)(this + 0x270);
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_222c);
  }
  else {
    *pfVar7 = local_222c;
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xd0) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_2240,"game/float_clouds9.rttex",auStack_2248);
  App::GetSmartFileName(&local_2238,uVar6,&local_2240);
  Surface::LoadFile((Surface *)pSVar5,&local_2238,0);
  if ((undefined8 *)(local_2238 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00c0912c to 00d0913b has its CatchHandler @ 00c09398 */
    piVar8 = (int *)(local_2238 + -8);
    do {
                    /* try { // try from 00c0913c to 00d0967f has its CatchHandler @ 00c08ef4 */
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_2238 + -0x18));
    }
  }
  if ((undefined8 *)(local_2240 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_2240 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_2240 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject(aRStack_d20);
  Background_Customizable::RenderObject::operator=((RenderObject *)&local_4d0,aRStack_d20);
  Background_Customizable::RenderObject::~RenderObject(aRStack_d20);
  local_4d0 = *(undefined8 *)(this + 0xd0);
  GetScreenRect();
  local_298 = 0.0;
  local_294 = local_224c - local_2254;
  local_2a0 = fVar9;
  GetScreenRect();
  local_4bb = 0;
  local_4a4 = 0;
  local_4a2 = 0;
  local_4a3 = 0;
  local_29c = fVar12 + (local_2260 - local_2268);
  local_4b8 = 0x40a00000;
  local_1b8 = 0;
  local_320 = 0;
  local_31c = 0;
  local_4b4 = 0;
  local_4b0 = 0;
  local_134 = 0;
  local_e0 = 0;
  local_4bc = 1;
  local_1ab = 1;
  local_4c0 = 400;
  local_208 = 1;
  local_204 = 1;
  local_288 = 0;
  local_284 = 0;
  local_1c0 = 0;
  local_200 = 0;
  local_1bc = 1;
  local_148 = 0;
  local_144 = 0;
  local_4c4 = fVar10 + (float)*(int *)(*(long *)(this + 200) + 0x2c) * 0.05 * param_1;
  local_4c8 = fVar11;
  local_3a0 = param_1;
  local_39c = param_1;
  local_1b4 = fVar11;
  local_1b0 = local_4c4;
  Background_Customizable::RenderObject::RenderObject(aRStack_1148,(RenderObject *)&local_4d0);
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_1148);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1148);
  local_226c = (float)RandomRangeFloat(0.0,6.2831855);
  pfVar7 = *(float **)(this + 0x278);
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_226c);
  }
  else {
    *pfVar7 = local_226c;
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xd8) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_2280,"game/float_clouds10.rttex",auStack_2288);
  App::GetSmartFileName(&local_2278,uVar6,&local_2280);
  Surface::LoadFile((Surface *)pSVar5,&local_2278,0);
  if ((undefined8 *)(local_2278 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_2278 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_2278 + -0x18));
    }
  }
  if ((undefined8 *)(local_2280 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_2280 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_2280 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject(aRStack_1570);
  Background_Customizable::RenderObject::operator=((RenderObject *)&local_4d0,aRStack_1570);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1570);
  local_4d0 = *(undefined8 *)(this + 0xd8);
  GetScreenRect();
  local_298 = 0.0;
  local_294 = local_228c - local_2294;
  local_2a0 = fVar9;
  GetScreenRect();
  local_4bb = 0;
  local_4a4 = 0;
  local_4a2 = 0;
  local_4a3 = 0;
  local_29c = fVar12 + (local_22a0 - local_22a8);
  local_4b8 = 0x40a00000;
  local_1b8 = 0;
  local_320 = 0;
  local_31c = 0;
  local_4b4 = 0;
  local_4b0 = 0;
  local_134 = 0;
  local_e0 = 0;
  local_4bc = 1;
  local_1ab = 1;
  local_4c0 = 400;
  local_208 = 1;
  local_204 = 1;
  local_288 = 0;
  local_284 = 0;
  local_1c0 = 0;
  local_200 = 0;
  local_1bc = 1;
  local_148 = 0;
  local_144 = 0;
  local_4c8 = fVar12 + fVar11;
  local_4c4 = fVar10 + (float)*(int *)(*(long *)(this + 200) + 0x2c) * 0.5 * param_1;
  local_3a0 = param_1;
  local_39c = param_1;
  local_1b4 = local_4c8;
  local_1b0 = local_4c4;
  Background_Customizable::RenderObject::RenderObject(aRStack_1998,(RenderObject *)&local_4d0);
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_1998);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1998);
  local_22ac = (float)RandomRangeFloat(0.0,6.2831855);
  pfVar7 = *(float **)(this + 0x278);
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_22ac);
  }
  else {
    *pfVar7 = local_22ac;
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xe0) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_22c0,"game/float_clouds11.rttex",auStack_22c8);
                    /* try { // try from 00c08ef4 to 00d08f2f has its CatchHandler @ 00c08ef4
                       catch() { ... } // from try @ 00c08ef4 with catch @ 00c08ef4
                       catch() { ... } // from try @ 00c0913c with catch @ 00c08ef4 */
  App::GetSmartFileName(&local_22b8,uVar6,&local_22c0);
  Surface::LoadFile((Surface *)pSVar5,&local_22b8,0);
  if ((undefined8 *)(local_22b8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_22b8 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_22b8 + -0x18));
    }
  }
  if ((undefined8 *)(local_22c0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_22c0 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_22c0 + -0x18));
    }
  }
                    /* try { // try from 00c08f30 to 00d08f37 has its CatchHandler @ 00c093a0 */
  Background_Customizable::RenderObject::RenderObject(aRStack_1dc0);
                    /* try { // try from 00c08f3c to 00d08f43 has its CatchHandler @ 00c093a8 */
  Background_Customizable::RenderObject::operator=((RenderObject *)&local_4d0,aRStack_1dc0);
                    /* try { // try from 00c08f48 to 00d08f4f has its CatchHandler @ 00c093b0 */
  Background_Customizable::RenderObject::~RenderObject(aRStack_1dc0);
  local_4d0 = *(undefined8 *)(this + 0xe0);
                    /* try { // try from 00c08f58 to 00d08f6b has its CatchHandler @ 00c09398 */
  GetScreenRect();
  local_298 = 0.0;
                    /* try { // try from 00c08f6c to 00d08f7f has its CatchHandler @ 00c093b8 */
  local_294 = local_22cc - local_22d4;
  local_2a0 = fVar9;
  GetScreenRect();
                    /* try { // try from 00c08f80 to 00d08f8f has its CatchHandler @ 00c093c0 */
                    /* try { // try from 00c08f90 to 00d08f9f has its CatchHandler @ 00c093c8 */
  local_4bb = 0;
  local_4a4 = 0;
  local_4a2 = 0;
  local_4a3 = 0;
  local_29c = fVar12 + (local_22e0 - local_22e8);
  local_4b8 = 0x40a00000;
  local_1b8 = 0;
  local_320 = 0;
  local_31c = 0;
  local_4b4 = 0;
                    /* try { // try from 00c08fcc to 00d08fdf has its CatchHandler @ 00c09398 */
  local_4b0 = 0;
  local_134 = 0;
  local_e0 = 0;
  local_4bc = 1;
  local_1ab = 1;
                    /* try { // try from 00c08fe0 to 00d08ff3 has its CatchHandler @ 00c09420 */
  local_4c0 = 400;
  local_208 = 1;
  local_204 = 1;
  local_288 = 0;
  local_284 = 0;
                    /* try { // try from 00c08ff4 to 00d09003 has its CatchHandler @ 00c09428 */
  local_1c0 = 0;
  local_200 = 0;
  local_1bc = 1;
  local_148 = 0;
                    /* try { // try from 00c09004 to 00d09013 has its CatchHandler @ 00c09430 */
  local_144 = 0;
  local_4c8 = fVar11 + param_1 * -12.5;
                    /* try { // try from 00c09034 to 00d0905b has its CatchHandler @ 00c09398 */
  local_4c4 = fVar10 + (float)*(int *)(*(long *)(this + 200) + 0x2c) * 0.875 * param_1;
  local_3a0 = param_1;
  local_39c = param_1;
  local_1b4 = local_4c8;
  local_1b0 = local_4c4;
  Background_Customizable::RenderObject::RenderObject(aRStack_21e8,(RenderObject *)&local_4d0);
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_21e8);
                    /* try { // try from 00c0905c to 00d0906f has its CatchHandler @ 00c09478 */
  Background_Customizable::RenderObject::~RenderObject(aRStack_21e8);
  local_22ec = (float)RandomRangeFloat(0.0,6.2831855);
                    /* try { // try from 00c09070 to 00d0907f has its CatchHandler @ 00c09480 */
  pfVar7 = *(float **)(this + 0x278);
                    /* try { // try from 00c09080 to 00d0908f has its CatchHandler @ 00c09488 */
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_22ec);
  }
  else {
    *pfVar7 = local_22ec;
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_4d0);
                    /* try { // try from 00c090b0 to 00d090d7 has its CatchHandler @ 00c09398 */
  if (lVar4 != local_a8) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00c090d8 to 00d090eb has its CatchHandler @ 00c094d0 */
  return;
}


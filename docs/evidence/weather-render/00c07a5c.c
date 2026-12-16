
/* WARNING: Removing unreachable block (ram,0x00c084cc) */
/* WARNING: Removing unreachable block (ram,0x00c0848c) */
/* WARNING: Removing unreachable block (ram,0x00c0844c) */
/* WARNING: Removing unreachable block (ram,0x00c0840c) */
/* WARNING: Removing unreachable block (ram,0x00c0842c) */
/* WARNING: Removing unreachable block (ram,0x00c0846c) */
/* WARNING: Removing unreachable block (ram,0x00c084ac) */
/* WARNING: Removing unreachable block (ram,0x00c084ec) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_FloatingIslands::SetupTopLeftIsland(float) */

void __thiscall
Background_FloatingIslands::SetupTopLeftIsland(Background_FloatingIslands *this,float param_1)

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
  float local_22dc;
  float local_22d8;
  float local_22d0;
  float local_22c4;
  float local_22bc;
  undefined1 auStack_22b8 [8];
  long local_22b0;
  long local_22a8;
  float local_229c;
  float local_2298;
  float local_2290;
  float local_2284;
  float local_227c;
  undefined1 auStack_2278 [8];
  long local_2270;
  long local_2268;
  float local_225c;
  float local_2258;
  float local_2250;
  float local_2244;
  float local_223c;
  undefined1 auStack_2238 [8];
  long local_2230;
  long local_2228;
  float local_221c;
  float local_2218;
  float local_2210;
  float local_2204;
  float local_21fc;
  undefined1 auStack_21f8 [8];
  long local_21f0;
  long local_21e8 [2];
  RenderObject aRStack_21d8 [1064];
  RenderObject aRStack_1db0 [1064];
  RenderObject aRStack_1988 [1064];
  RenderObject aRStack_1560 [1064];
  RenderObject aRStack_1138 [1064];
  RenderObject aRStack_d10 [1064];
  RenderObject aRStack_8e8 [1064];
  undefined8 local_4c0;
  float local_4b8;
  float local_4b4;
  undefined4 local_4b0;
  undefined1 local_4ac;
  undefined1 local_4ab;
  undefined4 local_4a8;
  undefined4 local_4a4;
  undefined4 local_4a0;
  undefined1 local_494;
  undefined1 local_493;
  undefined1 local_492;
  float local_390;
  float local_38c;
  undefined4 local_310;
  undefined4 local_30c;
  float local_290;
  float local_28c;
  float local_288;
  float local_284;
  undefined4 local_278;
  undefined4 local_274;
  undefined4 local_1f8;
  undefined4 local_1f4;
  undefined4 local_1f0;
  undefined4 local_1b0;
  undefined4 local_1ac;
  undefined4 local_1a8;
  float local_1a4;
  float local_1a0;
  undefined1 local_19b;
  undefined4 local_138;
  undefined1 local_134;
  undefined1 local_124;
  undefined4 local_d0;
  long local_98;
  
  lVar4 = ___stack_chk_guard;
  local_98 = ___stack_chk_guard;
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xa8) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_21f0,"game/float_land3.rttex",auStack_21f8);
  App::GetSmartFileName(local_21e8,uVar6,&local_21f0);
  Surface::LoadFile((Surface *)pSVar5,local_21e8,0);
  if ((undefined8 *)(local_21e8[0] + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_21e8[0] + -8);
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
      operator_delete((undefined8 *)(local_21e8[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_21f0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_21f0 + -8);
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
      operator_delete((undefined8 *)(local_21f0 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_4c0);
  local_4c0 = *(undefined8 *)(this + 0xa8);
  GetScreenRect();
  local_288 = 0.0;
  fVar9 = param_1 * 128.0;
  fVar10 = param_1 * -128.0;
  local_284 = fVar9 + (local_21fc - local_2204);
  local_290 = fVar10;
  GetScreenRect();
  local_493 = 0;
  local_28c = fVar9 + (local_2210 - local_2218);
  local_1a8 = 0;
  local_310 = 0;
  local_30c = 0;
  local_4a4 = 0;
  local_4a0 = 0;
  local_4a8 = 0x40a00000;
  local_124 = 0;
  local_d0 = 0;
  local_19b = 1;
  local_4b0 = 500;
  local_1f8 = 1;
  local_1f4 = 1;
  local_278 = 0;
  local_274 = 0;
  local_1b0 = 0;
  local_1f0 = 0;
  local_4ac = 1;
  local_4ab = 0;
  local_494 = 0;
  local_492 = 0;
  fVar12 = (local_28c - local_290) * 0.02 + local_290;
  local_1ac = 1;
  local_138 = 0;
  fVar11 = local_288 + local_284 * 0.05;
  local_134 = 0;
  local_4b8 = fVar12;
  local_4b4 = fVar11;
  local_390 = param_1;
  local_38c = param_1;
  local_1a4 = fVar12;
  local_1a0 = fVar11;
  Background_Customizable::RenderObject::RenderObject(aRStack_8e8,(RenderObject *)&local_4c0);
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_8e8);
  Background_Customizable::RenderObject::~RenderObject(aRStack_8e8);
  local_221c = (float)RandomRangeFloat(0.0,6.2831855);
  pfVar7 = *(float **)(this + 0x278);
  this_00 = (vector<float,std::allocator<float>> *)(this + 0x270);
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_221c);
  }
  else {
    *pfVar7 = local_221c;
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xb0) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_2230,"game/float_clouds6.rttex",auStack_2238);
  App::GetSmartFileName(&local_2228,uVar6,&local_2230);
  Surface::LoadFile((Surface *)pSVar5,&local_2228,0);
  if ((undefined8 *)(local_2228 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_2228 + -8);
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
      operator_delete((undefined8 *)(local_2228 + -0x18));
    }
  }
  if ((undefined8 *)(local_2230 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_2230 + -8);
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
      operator_delete((undefined8 *)(local_2230 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject(aRStack_d10);
  Background_Customizable::RenderObject::operator=((RenderObject *)&local_4c0,aRStack_d10);
  Background_Customizable::RenderObject::~RenderObject(aRStack_d10);
  local_4c0 = *(undefined8 *)(this + 0xb0);
  GetScreenRect();
  local_288 = 0.0;
  local_284 = local_223c - local_2244;
  local_290 = fVar10;
  GetScreenRect();
  local_4ab = 0;
  local_494 = 0;
  local_492 = 0;
  local_493 = 0;
  local_28c = fVar9 + (local_2250 - local_2258);
  local_4a8 = 0x40a00000;
  local_1a8 = 0;
  local_310 = 0;
  local_30c = 0;
  local_4a4 = 0;
  local_4a0 = 0;
  local_124 = 0;
  local_d0 = 0;
  local_19b = 1;
  local_4b0 = 400;
  local_4ac = 1;
  local_1f8 = 1;
  local_1f4 = 1;
  local_278 = 0;
  local_274 = 0;
  local_1b0 = 0;
  local_1f0 = 0;
  local_1ac = 1;
  local_138 = 0;
  local_134 = 0;
  local_4b8 = param_1 * 60.0 + fVar12;
  local_4b4 = fVar11 + (float)*(int *)(*(long *)(this + 0xa8) + 0x2c) * 0.1 * param_1;
  local_390 = param_1;
  local_38c = param_1;
  local_1a4 = local_4b8;
  local_1a0 = local_4b4;
  Background_Customizable::RenderObject::RenderObject(aRStack_1138,(RenderObject *)&local_4c0);
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_1138);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1138);
  local_225c = (float)RandomRangeFloat(0.0,6.2831855);
                    /* try { // try from 00c07ea0 to 00d07edf has its CatchHandler @ 00c07ea0
                       catch() { ... } // from try @ 00c07ea0 with catch @ 00c07ea0
                       catch() { ... } // from try @ 00c07ee8 with catch @ 00c07ea0 */
  pfVar7 = *(float **)(this + 0x278);
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_225c);
  }
  else {
    *pfVar7 = local_225c;
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
                    /* try { // try from 00c07ee0 to 00d07ee7 has its CatchHandler @ 00c07ffc */
  *(SurfaceAnim **)(this + 0xb8) = pSVar5;
                    /* try { // try from 00c07ee8 to 00d08013 has its CatchHandler @ 00c07ea0 */
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_2270,"game/float_clouds7.rttex",auStack_2278);
  App::GetSmartFileName(&local_2268,uVar6,&local_2270);
  Surface::LoadFile((Surface *)pSVar5,&local_2268,0);
  if ((undefined8 *)(local_2268 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_2268 + -8);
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
      operator_delete((undefined8 *)(local_2268 + -0x18));
    }
  }
  if ((undefined8 *)(local_2270 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_2270 + -8);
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
      operator_delete((undefined8 *)(local_2270 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject(aRStack_1560);
  Background_Customizable::RenderObject::operator=((RenderObject *)&local_4c0,aRStack_1560);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1560);
  local_4c0 = *(undefined8 *)(this + 0xb8);
  GetScreenRect();
  local_288 = 0.0;
  local_284 = local_227c - local_2284;
  local_290 = fVar10;
  GetScreenRect();
  local_4ab = 0;
  local_494 = 0;
  local_492 = 0;
  local_493 = 0;
  local_28c = fVar9 + (local_2290 - local_2298);
  local_4a8 = 0x40a00000;
  local_1a8 = 0;
  local_310 = 0;
  local_30c = 0;
  local_4a4 = 0;
  local_4a0 = 0;
  local_124 = 0;
  local_d0 = 0;
  local_4ac = 1;
  local_19b = 1;
  local_4b0 = 400;
                    /* catch() { ... } // from try @ 00c07ee0 with catch @ 00c07ffc */
  local_1f8 = 1;
  local_1f4 = 1;
  local_278 = 0;
  local_274 = 0;
  local_1b0 = 0;
  local_1f0 = 0;
  local_1ac = 1;
  local_138 = 0;
  local_134 = 0;
  local_4b8 = fVar12 + param_1 * -20.0;
  local_4b4 = fVar11 + (float)*(int *)(*(long *)(this + 0xa8) + 0x2c) * 0.415 * param_1;
  local_390 = param_1;
  local_38c = param_1;
  local_1a4 = local_4b8;
  local_1a0 = local_4b4;
  Background_Customizable::RenderObject::RenderObject(aRStack_1988,(RenderObject *)&local_4c0);
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_1988);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1988);
  local_229c = (float)RandomRangeFloat(0.0,6.2831855);
  pfVar7 = *(float **)(this + 0x278);
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_229c);
  }
  else {
    *pfVar7 = local_229c;
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xc0) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_22b0,"game/float_clouds8.rttex",auStack_22b8);
  App::GetSmartFileName(&local_22a8,uVar6,&local_22b0);
  Surface::LoadFile((Surface *)pSVar5,&local_22a8,0);
  if ((undefined8 *)(local_22a8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_22a8 + -8);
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
      operator_delete((undefined8 *)(local_22a8 + -0x18));
    }
  }
  if ((undefined8 *)(local_22b0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_22b0 + -8);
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
      operator_delete((undefined8 *)(local_22b0 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject(aRStack_1db0);
  Background_Customizable::RenderObject::operator=((RenderObject *)&local_4c0,aRStack_1db0);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1db0);
  local_4c0 = *(undefined8 *)(this + 0xc0);
  GetScreenRect();
  local_288 = 0.0;
  local_284 = local_22bc - local_22c4;
  local_290 = fVar10;
  GetScreenRect();
  local_4ab = 0;
  local_494 = 0;
  local_492 = 0;
  local_493 = 0;
  local_28c = fVar9 + (local_22d0 - local_22d8);
  local_4a8 = 0x40a00000;
  local_1a8 = 0;
  local_310 = 0;
  local_30c = 0;
  local_4a4 = 0;
  local_4a0 = 0;
  local_124 = 0;
  local_d0 = 0;
  local_19b = 1;
  local_4b0 = 400;
  local_4ac = 1;
  local_1f8 = 1;
  local_1f4 = 1;
  local_278 = 0;
  local_274 = 0;
  local_1b0 = 0;
  local_1f0 = 0;
  local_1ac = 1;
  local_138 = 0;
  local_134 = 0;
  local_4b8 = fVar12 + param_1 * -27.5;
  local_4b4 = fVar11 + (float)*(int *)(*(long *)(this + 0xa8) + 0x2c) * 0.8 * param_1;
  local_390 = param_1;
  local_38c = param_1;
  local_1a4 = local_4b8;
  local_1a0 = local_4b4;
  Background_Customizable::RenderObject::RenderObject(aRStack_21d8,(RenderObject *)&local_4c0);
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_21d8);
  Background_Customizable::RenderObject::~RenderObject(aRStack_21d8);
  local_22dc = (float)RandomRangeFloat(0.0,6.2831855);
  pfVar7 = *(float **)(this + 0x278);
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_22dc);
  }
  else {
    *pfVar7 = local_22dc;
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_4c0);
  if (lVar4 != local_98) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}


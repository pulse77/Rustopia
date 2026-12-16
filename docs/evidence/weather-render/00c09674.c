
/* WARNING: Removing unreachable block (ram,0x00c09e40) */
/* WARNING: Removing unreachable block (ram,0x00c09e00) */
/* WARNING: Removing unreachable block (ram,0x00c09dc0) */
/* WARNING: Removing unreachable block (ram,0x00c09de0) */
/* WARNING: Removing unreachable block (ram,0x00c09e20) */
/* WARNING: Removing unreachable block (ram,0x00c09e60) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_FloatingIslands::SetupCenterIsland(float) */

void __thiscall
Background_FloatingIslands::SetupCenterIsland(Background_FloatingIslands *this,float param_1)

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
  float local_1a3c;
  float local_1a38;
  float local_1a30;
  float local_1a24;
  float local_1a1c;
  undefined1 auStack_1a18 [8];
  long local_1a10;
  long local_1a08;
  float local_19fc;
  float local_19f8;
  float local_19f0;
  float local_19e4;
  float local_19dc;
  undefined1 auStack_19d8 [8];
  long local_19d0;
  long local_19c8;
  float local_19bc;
  float local_19b8;
  float local_19b0;
  float local_19a4;
  float local_199c;
  undefined1 auStack_1998 [8];
  long local_1990;
  long local_1988 [2];
  RenderObject aRStack_1978 [1064];
  RenderObject aRStack_1550 [1064];
  RenderObject aRStack_1128 [1064];
  RenderObject aRStack_d00 [1064];
  RenderObject aRStack_8d8 [1064];
  undefined8 local_4b0;
  float local_4a8;
  float local_4a4;
  undefined4 local_4a0;
  undefined1 local_49c;
  undefined1 local_49b;
  undefined4 local_498;
  undefined4 local_494;
  undefined4 local_490;
  undefined1 local_484;
  undefined1 local_483;
  undefined1 local_482;
  float local_380;
  float local_37c;
  undefined4 local_300;
  undefined4 local_2fc;
  float local_280;
  float local_27c;
  float local_278;
  float local_274;
  undefined4 local_268;
  undefined4 local_264;
  undefined4 local_1e8;
  undefined4 local_1e4;
  undefined4 local_1e0;
  undefined4 local_1a0;
  undefined4 local_19c;
  undefined4 local_198;
  float local_194;
  float local_190;
  undefined1 local_18b;
  undefined4 local_128;
  undefined1 local_124;
  undefined1 local_114;
  undefined4 local_c0;
  long local_88;
  
  lVar4 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
                    /* try { // try from 00c096b8 to 00d096ff has its CatchHandler @ 00c096b8
                       catch() { ... } // from try @ 00c096b8 with catch @ 00c096b8
                       catch() { ... } // from try @ 00c09900 with catch @ 00c096b8 */
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xe8) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_1990,"game/float_land1.rttex",auStack_1998);
                    /* try { // try from 00c09700 to 00d09707 has its CatchHandler @ 00c09b9c */
  App::GetSmartFileName(local_1988,uVar6,&local_1990);
                    /* try { // try from 00c09718 to 00d09723 has its CatchHandler @ 00c09b58 */
  Surface::LoadFile((Surface *)pSVar5,local_1988,0);
                    /* try { // try from 00c09730 to 00d09753 has its CatchHandler @ 00c09b60 */
  if ((undefined8 *)(local_1988[0] + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1988[0] + -8);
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
      operator_delete((undefined8 *)(local_1988[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_1990 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1990 + -8);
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
      operator_delete((undefined8 *)(local_1990 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_4b0);
  local_4b0 = *(undefined8 *)(this + 0xe8);
  GetScreenRect();
                    /* try { // try from 00c09768 to 00d0976f has its CatchHandler @ 00c09b58 */
                    /* try { // try from 00c09770 to 00d09783 has its CatchHandler @ 00c09ba4 */
  local_278 = 0.0;
  local_274 = local_199c - local_19a4;
  fVar9 = param_1 * -128.0;
  local_280 = fVar9;
                    /* try { // try from 00c09784 to 00d09793 has its CatchHandler @ 00c09bac */
  GetScreenRect();
                    /* try { // try from 00c09794 to 00d097a3 has its CatchHandler @ 00c09bb4 */
  fVar12 = param_1 * 128.0;
  local_483 = 0;
  local_27c = fVar12 + (local_19b0 - local_19b8);
  local_198 = 0;
                    /* try { // try from 00c097d0 to 00d097d7 has its CatchHandler @ 00c09b58 */
  local_300 = 0;
  local_2fc = 0;
                    /* try { // try from 00c097d8 to 00d097eb has its CatchHandler @ 00c09c0c */
  local_494 = 0;
  local_490 = 0;
  local_498 = 0x40a00000;
  local_114 = 0;
  local_c0 = 0;
                    /* try { // try from 00c097ec to 00d097fb has its CatchHandler @ 00c09c14 */
  local_18b = 1;
  local_4a0 = 500;
                    /* try { // try from 00c09800 to 00d0980b has its CatchHandler @ 00c09c1c */
  local_1e8 = 1;
  local_1e4 = 1;
  local_268 = 0;
  local_264 = 0;
  local_1a0 = 0;
  local_1e0 = 0;
  local_49c = 1;
  local_49b = 0;
  local_484 = 0;
                    /* try { // try from 00c09830 to 00d09837 has its CatchHandler @ 00c09b58 */
  local_482 = 0;
                    /* try { // try from 00c09838 to 00d0984b has its CatchHandler @ 00c09c64 */
  fVar11 = (local_27c - local_280) * 0.3 + local_280;
  local_19c = 1;
  local_128 = 0;
  fVar10 = local_278 + local_274 * 0.02;
                    /* try { // try from 00c0984c to 00d0985b has its CatchHandler @ 00c09c6c */
  local_124 = 0;
                    /* try { // try from 00c09860 to 00d0986b has its CatchHandler @ 00c09c74 */
  local_4a8 = fVar11;
  local_4a4 = fVar10;
  local_380 = param_1;
  local_37c = param_1;
  local_194 = fVar11;
  local_190 = fVar10;
  Background_Customizable::RenderObject::RenderObject(aRStack_8d8,(RenderObject *)&local_4b0);
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_8d8);
  Background_Customizable::RenderObject::~RenderObject(aRStack_8d8);
                    /* try { // try from 00c09894 to 00d0989b has its CatchHandler @ 00c09b58 */
                    /* try { // try from 00c0989c to 00d098af has its CatchHandler @ 00c09cbc */
  local_19bc = (float)RandomRangeFloat(0.0,6.2831855);
  pfVar7 = *(float **)(this + 0x278);
                    /* try { // try from 00c098b0 to 00d098bf has its CatchHandler @ 00c09cc4 */
  this_00 = (vector<float,std::allocator<float>> *)(this + 0x270);
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_19bc);
  }
  else {
    *pfVar7 = local_19bc;
                    /* try { // try from 00c098c0 to 00d098cf has its CatchHandler @ 00c09ccc */
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xf0) = pSVar5;
                    /* try { // try from 00c098f0 to 00d098ff has its CatchHandler @ 00c09b58 */
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
                    /* try { // try from 00c09900 to 00d09e6b has its CatchHandler @ 00c096b8 */
  FUN_010edbf8(&local_19d0,"game/float_clouds1.rttex",auStack_19d8);
  App::GetSmartFileName(&local_19c8,uVar6,&local_19d0);
  Surface::LoadFile((Surface *)pSVar5,&local_19c8,0);
  if ((undefined8 *)(local_19c8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_19c8 + -8);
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
      operator_delete((undefined8 *)(local_19c8 + -0x18));
    }
  }
  if ((undefined8 *)(local_19d0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_19d0 + -8);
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
      operator_delete((undefined8 *)(local_19d0 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject(aRStack_d00);
  Background_Customizable::RenderObject::operator=((RenderObject *)&local_4b0,aRStack_d00);
  Background_Customizable::RenderObject::~RenderObject(aRStack_d00);
  local_4b0 = *(undefined8 *)(this + 0xf0);
  GetScreenRect();
  local_278 = 0.0;
  local_274 = local_19dc - local_19e4;
  local_280 = fVar9;
  GetScreenRect();
  local_49b = 0;
  local_484 = 0;
  local_482 = 0;
  local_483 = 0;
  local_27c = fVar12 + (local_19f0 - local_19f8);
  local_498 = 0x40a00000;
  local_198 = 0;
  local_300 = 0;
  local_2fc = 0;
  local_494 = 0;
  local_490 = 0;
  local_114 = 0;
  local_c0 = 0;
  local_49c = 1;
  local_18b = 1;
  local_4a0 = 400;
  local_1e8 = 1;
  local_1e4 = 1;
  local_268 = 0;
  local_264 = 0;
  local_1a0 = 0;
  local_1e0 = 0;
  local_19c = 1;
  local_128 = 0;
  local_124 = 0;
  local_4a8 = fVar11 - fVar12;
  local_4a4 = fVar10 + (float)*(int *)(*(long *)(this + 0xe8) + 0x2c) * 0.65 * param_1;
  local_380 = param_1;
  local_37c = param_1;
  local_194 = local_4a8;
  local_190 = local_4a4;
  Background_Customizable::RenderObject::RenderObject(aRStack_1128,(RenderObject *)&local_4b0);
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_1128);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1128);
  local_19fc = (float)RandomRangeFloat(0.0,6.2831855);
  pfVar7 = *(float **)(this + 0x278);
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_19fc);
  }
  else {
    *pfVar7 = local_19fc;
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  pSVar5 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(pSVar5);
  *(SurfaceAnim **)(this + 0xf8) = pSVar5;
  *(undefined4 *)(pSVar5 + 0x38) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_1a10,"game/float_clouds2.rttex",auStack_1a18);
  App::GetSmartFileName(&local_1a08,uVar6,&local_1a10);
  Surface::LoadFile((Surface *)pSVar5,&local_1a08,0);
  if ((undefined8 *)(local_1a08 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1a08 + -8);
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
      operator_delete((undefined8 *)(local_1a08 + -0x18));
    }
  }
  if ((undefined8 *)(local_1a10 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_1a10 + -8);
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
      operator_delete((undefined8 *)(local_1a10 + -0x18));
    }
  }
  Background_Customizable::RenderObject::RenderObject(aRStack_1550);
  Background_Customizable::RenderObject::operator=((RenderObject *)&local_4b0,aRStack_1550);
  Background_Customizable::RenderObject::~RenderObject(aRStack_1550);
  local_4b0 = *(undefined8 *)(this + 0xf8);
                    /* catch() { ... } // from try @ 00c09718 with catch @ 00c09b58
                       catch() { ... } // from try @ 00c09768 with catch @ 00c09b58
                       catch() { ... } // from try @ 00c097d0 with catch @ 00c09b58
                       catch() { ... } // from try @ 00c09830 with catch @ 00c09b58
                       catch() { ... } // from try @ 00c09894 with catch @ 00c09b58
                       catch() { ... } // from try @ 00c098f0 with catch @ 00c09b58 */
                    /* catch() { ... } // from try @ 00c09730 with catch @ 00c09b60 */
  GetScreenRect();
  local_278 = 0.0;
  local_274 = local_1a1c - local_1a24;
  local_280 = fVar9;
  GetScreenRect();
  local_49b = 0;
                    /* catch() { ... } // from try @ 00c09700 with catch @ 00c09b9c */
  local_484 = 0;
  local_482 = 0;
                    /* catch() { ... } // from try @ 00c09770 with catch @ 00c09ba4 */
  local_483 = 0;
  local_27c = fVar12 + (local_1a30 - local_1a38);
                    /* catch() { ... } // from try @ 00c09784 with catch @ 00c09bac */
  local_498 = 0x40a00000;
                    /* catch() { ... } // from try @ 00c09794 with catch @ 00c09bb4 */
  local_198 = 0;
  local_300 = 0;
  local_2fc = 0;
  local_494 = 0;
  local_490 = 0;
  local_114 = 0;
  local_c0 = 0;
  local_18b = 1;
  local_4a0 = 400;
  local_49c = 1;
  local_1e8 = 1;
  local_1e4 = 1;
  local_268 = 0;
  local_264 = 0;
  local_1a0 = 0;
  local_1e0 = 0;
  local_19c = 1;
  local_128 = 0;
  local_124 = 0;
                    /* catch() { ... } // from try @ 00c097d8 with catch @ 00c09c0c */
                    /* catch() { ... } // from try @ 00c097ec with catch @ 00c09c14 */
                    /* catch() { ... } // from try @ 00c09800 with catch @ 00c09c1c */
  local_4a8 = fVar11 + param_1 * -64.0;
  local_4a4 = fVar10 + (float)*(int *)(*(long *)(this + 0xe8) + 0x2c) * 0.1 * param_1;
  local_380 = param_1;
  local_37c = param_1;
  local_194 = local_4a8;
  local_190 = local_4a4;
  Background_Customizable::RenderObject::RenderObject(aRStack_1978,(RenderObject *)&local_4b0);
                    /* catch() { ... } // from try @ 00c09838 with catch @ 00c09c64 */
  Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_1978);
                    /* catch() { ... } // from try @ 00c0984c with catch @ 00c09c6c */
  Background_Customizable::RenderObject::~RenderObject(aRStack_1978);
                    /* catch() { ... } // from try @ 00c09860 with catch @ 00c09c74 */
  local_1a3c = (float)RandomRangeFloat(0.0,6.2831855);
  pfVar7 = *(float **)(this + 0x278);
  if (pfVar7 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>(this_00,&local_1a3c);
  }
  else {
    *pfVar7 = local_1a3c;
    *(float **)(this + 0x278) = pfVar7 + 1;
  }
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_4b0);
                    /* catch() { ... } // from try @ 00c0989c with catch @ 00c09cbc */
  if (lVar4 != local_88) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* catch() { ... } // from try @ 00c098b0 with catch @ 00c09cc4 */
                    /* catch() { ... } // from try @ 00c098c0 with catch @ 00c09ccc */
  return;
}


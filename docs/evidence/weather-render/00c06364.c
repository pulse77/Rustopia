
/* WARNING: Removing unreachable block (ram,0x00c0663c) */
/* WARNING: Removing unreachable block (ram,0x00c0665c) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Volcano::AddVolcanicClouds(float) */

void __thiscall Background_Volcano::AddVolcanicClouds(Background_Volcano *this,float param_1)

{
  char cVar1;
  bool bVar2;
  long lVar3;
  int iVar4;
  SurfaceAnim *this_00;
  undefined8 uVar5;
  int *piVar6;
  int iVar7;
  float local_500;
  float local_4f8;
  float local_4ec;
  float local_4e4;
  undefined1 auStack_4e0 [8];
  long local_4d8;
  long local_4d0 [2];
  undefined8 local_4c0;
  float local_4b8;
  float fStack_4b4;
  undefined4 local_4b0;
  undefined2 local_4ac;
  undefined4 local_4a8;
  undefined4 local_4a4;
  undefined4 uStack_4a0;
  undefined1 local_494;
  undefined1 local_493;
  undefined1 local_492;
  undefined4 local_490;
  undefined4 local_48c;
  float local_390;
  float local_38c;
  undefined4 local_310;
  undefined4 local_30c;
  undefined4 local_290;
  float local_28c;
  undefined4 local_288;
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
  undefined4 local_d4;
  undefined4 local_d0;
  long local_98;
  
  lVar3 = ___stack_chk_guard;
  local_98 = ___stack_chk_guard;
  this_00 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(this_00);
  *(SurfaceAnim **)(this + 0xd0) = this_00;
  *(undefined4 *)(this_00 + 0x38) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_4d8,"game/mtn_cloud_01.rttex",auStack_4e0);
  App::GetSmartFileName(local_4d0,uVar5,&local_4d8);
  Surface::LoadFile((Surface *)this_00,local_4d0,0);
  if ((undefined8 *)(local_4d0[0] + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_4d0[0] + -8);
    do {
      iVar7 = *piVar6;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar2) {
        *piVar6 = iVar7 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar7 < 1) {
      operator_delete((undefined8 *)(local_4d0[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_4d8 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_4d8 + -8);
    do {
      iVar7 = *piVar6;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar2) {
        *piVar6 = iVar7 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar7 < 1) {
      operator_delete((undefined8 *)(local_4d8 + -0x18));
    }
  }
  iVar7 = 0;
  do {
    Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_4c0);
    local_4c0 = *(undefined8 *)(this + 0xd0);
    GetScreenRect();
    local_288 = 0;
    local_290 = 0;
    local_284 = local_4e4 - local_4ec;
    GetScreenRect();
    local_4ac = 1;
    local_494 = 1;
    local_28c = local_4f8 - local_500;
    local_490 = RandomRangeFloat(-100.0,100.0);
    local_48c = 0xc2c80000;
    local_d4 = 0xffffff80;
    local_492 = 0;
    local_493 = 0;
    local_1a8 = 0;
    local_310 = 0x3f800000;
    local_30c = 0x3f800000;
    local_4a4 = 0;
    uStack_4a0 = 0;
    local_4a8 = 0x41a00000;
    local_19b = 1;
    local_4b0 = 500;
    local_1f8 = 1;
    local_1f4 = 1;
    local_278 = 0;
    local_274 = 0;
    local_1b0 = 0;
    local_1f0 = 0;
    local_1ac = 1;
    local_138 = 0;
    local_390 = param_1 * 0.5;
    local_38c = param_1 * 0.5;
    iVar4 = Random(2);
    local_134 = iVar4 == 0;
    iVar4 = Random(2);
    local_124 = iVar4 == 0;
    local_d0 = 1;
    fStack_4b4 = (float)RandomRangeFloat(-500.0,0.0);
    local_1a4 = *(float *)(this + 0x26c);
    local_1a0 = *(float *)(this + 0x270);
    local_4b8 = local_1a4 + 0.0;
    fStack_4b4 = fStack_4b4 + local_1a0;
    if (*(RenderObject **)(this + 0x280) == *(RenderObject **)(this + 0x288)) {
      std::
      vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
      ::_M_emplace_back_aux<Background_Customizable::RenderObject_const&>
                ((vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
                  *)(this + 0x278),(RenderObject *)&local_4c0);
    }
    else {
      Background_Customizable::RenderObject::RenderObject
                (*(RenderObject **)(this + 0x280),(RenderObject *)&local_4c0);
      *(long *)(this + 0x280) = *(long *)(this + 0x280) + 0x428;
    }
    Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_4c0);
    iVar7 = iVar7 + 1;
  } while (iVar7 < 0x80);
  if (lVar3 != local_98) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}


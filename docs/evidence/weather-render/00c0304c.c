/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_DigitalRain::Update() */

void __thiscall Background_DigitalRain::Update(Background_DigitalRain *this)

{
  long lVar1;
  uint uVar2;
  long lVar3;
  long lVar4;
  long lVar5;
  int iVar6;
  float fVar7;
  float fVar8;
  undefined8 local_b0;
  undefined8 uStack_a8;
  undefined8 local_a0;
  undefined8 uStack_98;
  undefined8 local_90;
  undefined8 uStack_88;
  undefined8 local_80;
  undefined8 uStack_78;
  undefined8 local_70;
  undefined8 uStack_68;
  long local_58;

  lVar1 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  lVar3 = GetBaseApp();
  fVar8 = (float)*(int *)(lVar3 + 0x308) / 1000.0;
  GetCamera();
  WorldCamera::GetViewableWorldRect();
  if ((0.0 < *(float *)(this + 0x9c)) &&
     (fVar7 = *(float *)(this + 0x9c) - fVar8, *(float *)(this + 0x9c) = fVar7, fVar7 <= 0.0)) {
    *(undefined4 *)(this + 0x9c) = 0;
    std::
    _Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
    ::_M_erase((_Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
                *)g_PositionSet,(_Rb_tree_node *)g_PositionSet._16_8_);
    lVar3 = 0;
    g_PositionSet._32_8_ = 0x15f9f60;
    g_PositionSet._40_8_ = 0;
    g_PositionSet._24_8_ = 0x15f9f60;
    g_PositionSet._16_8_ = 0;
    do {
      lVar4 = *(long *)(this + 0xa8);
      *(undefined4 *)((DigitalRainString *)(lVar4 + lVar3) + 0x10) = 0xffffffff;
      uStack_78 = uStack_68;
      local_80 = local_70;
      DigitalRainString::Init((DigitalRainString *)(lVar4 + lVar3),&local_80,0xffffffff);
      lVar3 = lVar3 + 0x30;
    } while (lVar3 != 0x5a0);
    lVar3 = 0;
    lVar4 = 200;
    do {
      lVar5 = *(long *)(this + 0xc0);
      *(undefined4 *)((DigitalRainString *)(lVar5 + lVar3) + 0x10) = 0xffffffff;
      uStack_88 = uStack_68;
      local_90 = local_70;
      DigitalRainString::Init((DigitalRainString *)(lVar5 + lVar3),&local_90,0xffffffff);
      lVar3 = lVar3 + 0x30;
      lVar4 = lVar4 + -1;
    } while (lVar4 != 0);
  }
  lVar3 = 0;
  iVar6 = 0;
  do {
    uStack_98 = uStack_68;
    local_a0 = local_70;
    uVar2 = DigitalRainString::Update
                      ((DigitalRainString *)0x3f333333,*(long *)(this + 0xa8) + lVar3,&local_a0);
    lVar3 = lVar3 + 0x30;
    iVar6 = (uVar2 & 1) + iVar6;
  } while (lVar3 != 0x5a0);
  lVar3 = 0;
  lVar4 = 200;
  do {
    uStack_a8 = uStack_68;
    local_b0 = local_70;
    uVar2 = DigitalRainString::Update
                      ((DigitalRainString *)0x3ecccccd,*(long *)(this + 0xc0) + lVar3,&local_b0);
    lVar3 = lVar3 + 0x30;
    iVar6 = (uVar2 & 1) + iVar6;
    lVar4 = lVar4 + -1;
  } while (lVar4 != 0);
  if (0x2e < iVar6) {
    *(float *)(this + 0x9c) = fVar8;
  }
  if (lVar1 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

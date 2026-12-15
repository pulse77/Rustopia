/* WARNING: Removing unreachable block (ram,0x00c01c74) */
/* WARNING: Removing unreachable block (ram,0x00c01d90) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_DigitalRain::Init(bool) */

void __thiscall Background_DigitalRain::Init(Background_DigitalRain *this,bool param_1)

{
  char cVar1;
  bool bVar2;
  long *plVar3;
  long *plVar4;
  long *plVar5;
  GameLogicComponent *this_00;
  long lVar6;
  undefined8 *puVar7;
  int *piVar8;
  code *pcVar9;
  int iVar10;
  int iVar11;
  undefined4 local_f8;
  undefined4 local_f4;
  undefined4 local_f0;
  undefined4 local_ec;
  undefined8 local_e8;
  undefined8 uStack_e0;
  undefined4 local_d8;
  undefined4 uStack_d4;
  long *local_d0;
  long *local_c8;
  undefined8 uStack_c0;
  undefined4 local_b8;
  undefined4 local_b4;
  undefined4 local_b0;
  undefined4 local_ac;
  undefined8 local_a8;
  undefined8 uStack_a0;
  undefined4 local_98;
  undefined4 uStack_94;
  long *local_90;
  long *local_88;
  undefined8 uStack_80;
  undefined4 local_78;
  undefined4 local_74;
  long local_68;

  local_68 = ___stack_chk_guard;
  *(undefined4 *)(this + 0x9c) = 0;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar6 = GameLogicComponent::GetTileMap(this_00);
    iVar10 = *(int *)(lVar6 + 8);
    iVar11 = *(int *)(lVar6 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar10 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar11 * 32.0;
  }
  pcVar9 = *(code **)(*(long *)this + 0x30);
  lVar6 = GetCamera();
  local_78 = *(undefined4 *)(lVar6 + 0x20);
  local_74 = *(undefined4 *)(lVar6 + 0x24);
  (*pcVar9)(this,&local_78);
  std::
  _Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
  ::_M_erase((_Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
              *)g_PositionSet,(_Rb_tree_node *)g_PositionSet._16_8_);
  g_PositionSet._32_8_ = 0x15f9f60;
  g_PositionSet._40_8_ = 0;
  g_PositionSet._24_8_ = 0x15f9f60;
  g_PositionSet._16_8_ = 0;
  iVar10 = 0;
  do {
    local_98 = 0xffffffff;
    local_88 = (long *)0x0;
    uStack_80 = 0;
    local_90 = (long *)0x0;
    local_b8 = *(undefined4 *)(this + 0x30);
    local_b4 = *(undefined4 *)(this + 0x34);
    local_b0 = *(undefined4 *)(this + 0x38);
    local_ac = *(undefined4 *)(this + 0x3c);
    DigitalRainString::Init((DigitalRainString *)&local_a8,&local_b8,0xffffffff);
    puVar7 = *(undefined8 **)(this + 0xb0);
    if (puVar7 == *(undefined8 **)(this + 0xb8)) {
      std::vector<DigitalRainString,std::allocator<DigitalRainString>>::
      _M_emplace_back_aux<DigitalRainString_const&>
                ((vector<DigitalRainString,std::allocator<DigitalRainString>> *)(this + 0xa8),
                 (DigitalRainString *)&local_a8);
      plVar3 = local_90;
      plVar4 = local_88;
    }
    else {
      puVar7[2] = CONCAT44(uStack_94,local_98);
      puVar7[1] = uStack_a0;
      *puVar7 = local_a8;
      std::vector<std::string,std::allocator<std::string>>::vector
                ((vector<std::string,std::allocator<std::string>> *)(puVar7 + 3),(vector *)&local_90
                );
      *(long *)(this + 0xb0) = *(long *)(this + 0xb0) + 0x30;
      plVar3 = local_90;
      plVar4 = local_88;
    }
    for (; plVar5 = local_88, plVar3 != local_88; plVar3 = plVar3 + 1) {
      puVar7 = (undefined8 *)(*plVar3 + -0x18);
      local_88 = plVar4;
      if (puVar7 != &DAT_016128d0) {
        piVar8 = (int *)(*plVar3 + -8);
        do {
          iVar11 = *piVar8;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
          if (bVar2) {
            *piVar8 = iVar11 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar11 < 1) {
          operator_delete(puVar7);
        }
      }
      plVar4 = local_88;
      local_88 = plVar5;
    }
    local_88 = plVar4;
    if (local_90 != (long *)0x0) {
      operator_delete(local_90);
    }
    iVar10 = iVar10 + 1;
  } while (iVar10 < 0x1e);
  iVar10 = 0;
  do {
    local_d8 = 0xffffffff;
    local_c8 = (long *)0x0;
    uStack_c0 = 0;
    local_d0 = (long *)0x0;
    local_f8 = *(undefined4 *)(this + 0x30);
    local_f4 = *(undefined4 *)(this + 0x34);
    local_f0 = *(undefined4 *)(this + 0x38);
    local_ec = *(undefined4 *)(this + 0x3c);
    DigitalRainString::Init((DigitalRainString *)&local_e8,&local_f8,0xffffffff);
    puVar7 = *(undefined8 **)(this + 200);
    if (puVar7 == *(undefined8 **)(this + 0xd0)) {
      std::vector<DigitalRainString,std::allocator<DigitalRainString>>::
      _M_emplace_back_aux<DigitalRainString_const&>
                ((vector<DigitalRainString,std::allocator<DigitalRainString>> *)(this + 0xc0),
                 (DigitalRainString *)&local_e8);
      plVar3 = local_d0;
      plVar4 = local_c8;
    }
    else {
      puVar7[2] = CONCAT44(uStack_d4,local_d8);
      puVar7[1] = uStack_e0;
      *puVar7 = local_e8;
      std::vector<std::string,std::allocator<std::string>>::vector
                ((vector<std::string,std::allocator<std::string>> *)(puVar7 + 3),(vector *)&local_d0
                );
      *(long *)(this + 200) = *(long *)(this + 200) + 0x30;
      plVar3 = local_d0;
      plVar4 = local_c8;
    }
    for (; plVar5 = local_c8, plVar3 != local_c8; plVar3 = plVar3 + 1) {
      puVar7 = (undefined8 *)(*plVar3 + -0x18);
      local_c8 = plVar4;
      if (puVar7 != &DAT_016128d0) {
        piVar8 = (int *)(*plVar3 + -8);
        do {
          iVar11 = *piVar8;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar8,0x10);
          if (bVar2) {
            *piVar8 = iVar11 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar11 < 1) {
          operator_delete(puVar7);
        }
      }
      plVar4 = local_c8;
      local_c8 = plVar5;
    }
    local_c8 = plVar4;
    if (local_d0 != (long *)0x0) {
      operator_delete(local_d0);
    }
    iVar10 = iVar10 + 1;
  } while (iVar10 < 200);
  if (___stack_chk_guard == local_68) {
                    /* catch() { ... } // from try @ 00c017e0 with catch @ 00c01e0c
                       catch() { ... } // from try @ 00c01858 with catch @ 00c01e0c
                       catch() { ... } // from try @ 00c018b4 with catch @ 00c01e0c
                       catch() { ... } // from try @ 00c01928 with catch @ 00c01e0c
                       catch() { ... } // from try @ 00c01988 with catch @ 00c01e0c
                       catch() { ... } // from try @ 00c019e8 with catch @ 00c01e0c
                       catch() { ... } // from try @ 00c01a48 with catch @ 00c01e0c */
                    /* catch() { ... } // from try @ 00c01950 with catch @ 00c01e14 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

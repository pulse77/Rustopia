/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Spooky::Init(bool) */

void __thiscall Background_Spooky::Init(Background_Spooky *this,bool param_1)

{
  long lVar1;
  GameLogicComponent *this_00;
  long lVar2;
  undefined8 *puVar3;
  int iVar4;
  undefined4 uVar5;
  int iVar6;
  undefined8 local_88;
  undefined4 uStack_80;
  undefined4 uStack_7c;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  float local_60;
  float fStack_5c;
  float local_58;
  float fStack_54;
  float local_50;
  float fStack_4c;
  long local_48;

  lVar1 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar2 = GameLogicComponent::GetTileMap(this_00);
    iVar4 = *(int *)(lVar2 + 8);
    iVar6 = *(int *)(lVar2 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar4 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar6 * 32.0;
  }
  GetScreenRect();
  local_60 = (local_50 - local_58) * 0.0009765625;
  fStack_5c = (fStack_4c - fStack_54) * 0.0009765625;
  (**(code **)(*(long *)this + 0x30))(this,&local_60);
  iVar4 = 0x32;
  do {
    uStack_80 = 0xbf800000;
    puVar3 = *(undefined8 **)(this + 0x2a0);
    if (puVar3 == *(undefined8 **)(this + 0x2a8)) {
      std::vector<SpookyBat,std::allocator<SpookyBat>>::_M_emplace_back_aux<SpookyBat_const&>
                ((vector<SpookyBat,std::allocator<SpookyBat>> *)(this + 0x298),
                 (SpookyBat *)&local_88);
    }
    else {
      puVar3[4] = local_68;
      puVar3[3] = uStack_70;
      puVar3[2] = local_78;
      puVar3[1] = CONCAT44(uStack_7c,0xbf800000);
      *puVar3 = local_88;
      *(long *)(this + 0x2a0) = *(long *)(this + 0x2a0) + 0x28;
    }
    iVar4 = iVar4 + -1;
  } while (iVar4 != 0);
  uVar5 = RandomRangeFloat(5.0,30.0);
  *(undefined4 *)(this + 0xb4) = uVar5;
  if (lVar1 == local_48) {
                    /* catch() { ... } // from try @ 00b03088 with catch @ 00b03b14 */
                    /* catch() { ... } // from try @ 00b03354 with catch @ 00b03b18 */
                    /* catch() { ... } // from try @ 00b035dc with catch @ 00b03b1c */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

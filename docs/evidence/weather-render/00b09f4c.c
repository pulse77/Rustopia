/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_GrowchHappy::Init(bool) */

void __thiscall Background_GrowchHappy::Init(Background_GrowchHappy *this,bool param_1)

{
  undefined8 *puVar1;
  long lVar2;
  Growch2 *this_00;
  GameLogicComponent *this_01;
  long lVar3;
  code *pcVar4;
  int iVar5;
  float fVar6;
  int iVar7;
  float fVar8;
  undefined8 local_80;
  undefined8 uStack_78;
  undefined8 local_68;
  undefined8 uStack_60;
  undefined4 local_58;
  undefined8 local_50;
  undefined8 uStack_48;
  undefined4 local_40;
  undefined4 local_3c;
  long local_38;

  lVar2 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  *(undefined4 *)(this + 0x9c) = 0;
  *(undefined8 *)(this + 0xa4) = 0;
  this_00 = operator_new(0x1e8);
  Growch2::Growch2(this_00,(Background *)this);
  *(Growch2 **)(this + 0x118) = this_00;
  if (param_1) {
    this_01 = (GameLogicComponent *)GetGameLogic();
    lVar3 = GameLogicComponent::GetTileMap(this_01);
    iVar5 = *(int *)(lVar3 + 8);
    iVar7 = *(int *)(lVar3 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    lVar3 = *(long *)(this + 0x118);
    fVar8 = (float)iVar7 * 32.0;
    fVar6 = (float)iVar5 * 32.0;
    *(float *)(this + 0x38) = fVar6;
    *(float *)(this + 0x3c) = fVar8;
    *(float *)(lVar3 + 0x1bc) = (fVar6 + 0.0) * 0.5;
    *(float *)(lVar3 + 0x1c0) = (fVar8 + 0.0) * 0.5 + 6.0;
  }
  pcVar4 = *(code **)(*(long *)this + 0x30);
  lVar3 = GetCamera();
  local_40 = *(undefined4 *)(lVar3 + 0x20);
  local_3c = *(undefined4 *)(lVar3 + 0x24);
  (*pcVar4)(this,&local_40);
  GetCamera();
                    /* catch() { ... } // from try @ 00b09728 with catch @ 00b0a020
                       catch() { ... } // from try @ 00b09778 with catch @ 00b0a020
                       catch() { ... } // from try @ 00b0983c with catch @ 00b0a020
                       catch() { ... } // from try @ 00b098b0 with catch @ 00b0a020 */
  WorldCamera::GetViewableWorldRect();
                    /* catch() { ... } // from try @ 00b09620 with catch @ 00b0a028 */
  iVar5 = 0xfa;
  do {
    uStack_78 = uStack_48;
    local_80 = local_50;
    Snowflake::Init((Snowflake *)&local_68,&local_80,0xffffffff);
    puVar1 = *(undefined8 **)(this + 0x130);
    if (puVar1 == *(undefined8 **)(this + 0x138)) {
      std::vector<Snowflake,std::allocator<Snowflake>>::_M_emplace_back_aux<Snowflake_const&>
                ((vector<Snowflake,std::allocator<Snowflake>> *)(this + 0x128),
                 (Snowflake *)&local_68);
    }
    else {
      *(undefined4 *)(puVar1 + 2) = local_58;
      puVar1[1] = uStack_60;
      *puVar1 = local_68;
                    /* catch() { ... } // from try @ 00b09664 with catch @ 00b0a068 */
      *(long *)(this + 0x130) = *(long *)(this + 0x130) + 0x14;
    }
    iVar5 = iVar5 + -1;
  } while (iVar5 != 0);
  if (lVar2 == local_38) {
                    /* catch() { ... } // from try @ 00b098bc with catch @ 00b0a0a0 */
    return;
  }
                    /* WARNING: Subroutine does not return */
                    /* catch() { ... } // from try @ 00b09650 with catch @ 00b0a0bc */
  __stack_chk_fail();
}

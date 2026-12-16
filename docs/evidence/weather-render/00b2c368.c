/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Haze::Init(bool) */

void __thiscall Background_Haze::Init(Background_Haze *this,bool param_1)

{
  long lVar1;
  GameLogicComponent *this_00;
  long lVar2;
  undefined8 *puVar3;
  int iVar4;
  int iVar5;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined8 uStack_60;
  undefined8 local_58;
  float local_50;
  float fStack_4c;
  float local_48;
  float fStack_44;
  float local_40;
  float fStack_3c;
  long local_38;

  lVar1 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  if (param_1) {
                    /* catch() { ... } // from try @ 00b2be4c with catch @ 00b2c394 */
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar2 = GameLogicComponent::GetTileMap(this_00);
                    /* catch() { ... } // from try @ 00b2be60 with catch @ 00b2c39c */
    iVar4 = *(int *)(lVar2 + 8);
    iVar5 = *(int *)(lVar2 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar4 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar5 * 32.0;
  }
  GetScreenRect();
  local_50 = (local_40 - local_48) * 0.0009765625;
  fStack_4c = (fStack_3c - fStack_44) * 0.0009765625;
                    /* catch() { ... } // from try @ 00b2beac with catch @ 00b2c3f8 */
                    /* catch() { ... } // from try @ 00b2beec with catch @ 00b2c3fc */
  (**(code **)(*(long *)this + 0x30))(this,&local_50);
  puVar3 = *(undefined8 **)(this + 0x1e0);
  lVar2 = 0;
  *(undefined8 **)(this + 0x1e8) = puVar3;
  while( true ) {
                    /* try { // try from 00b2c420 to 00c2c42b has its CatchHandler @ 00b2c544 */
    if (puVar3 == *(undefined8 **)(this + 0x1f0)) {
                    /* try { // try from 00b2c458 to 00c2c487 has its CatchHandler @ 00b2c48c */
      std::vector<Haze,std::allocator<Haze>>::_M_emplace_back_aux<Haze>
                ((vector<Haze,std::allocator<Haze>> *)(this + 0x1e0),(Haze *)&local_88);
    }
    else {
      puVar3[6] = local_58;
      puVar3[5] = uStack_60;
      puVar3[4] = local_68;
      puVar3[3] = uStack_70;
      puVar3[2] = local_78;
      puVar3[1] = uStack_80;
      *puVar3 = local_88;
      *(long *)(this + 0x1e8) = *(long *)(this + 0x1e8) + 0x38;
    }
    Haze::Init((Haze *)(*(long *)(this + 0x1e0) + lVar2),this,true);
    lVar2 = lVar2 + 0x38;
    if (lVar2 == 0x460) break;
    puVar3 = *(undefined8 **)(this + 0x1e8);
  }
                    /* try { // try from 00b2c488 to 00c2c547 has its CatchHandler @ 00b2bd70 */
                    /* catch() { ... } // from try @ 00b2c458 with catch @ 00b2c48c */
  if (lVar1 == local_38) {
                    /* catch() { ... } // from try @ 00b2bff8 with catch @ 00b2c494 */
                    /* catch() { ... } // from try @ 00b2c03c with catch @ 00b2c498 */
    return;
  }
                    /* WARNING: Subroutine does not return */
                    /* catch() { ... } // from try @ 00b2bf60 with catch @ 00b2c4a4 */
  __stack_chk_fail();
}

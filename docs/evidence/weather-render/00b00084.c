/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_City::Init(bool) */

void __thiscall Background_City::Init(Background_City *this,bool param_1)

{
  undefined8 *puVar1;
  long lVar2;
  GameLogicComponent *this_00;
  long lVar3;
  int iVar4;
  int iVar5;
  undefined8 local_70;
  undefined4 uStack_68;
  float fStack_64;
  float local_60;
  float fStack_5c;
  float local_58;
  float fStack_54;
  float local_50;
  float fStack_4c;
  long local_48;

  lVar2 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar3 = GameLogicComponent::GetTileMap(this_00);
    iVar4 = *(int *)(lVar3 + 8);
    iVar5 = *(int *)(lVar3 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar4 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar5 * 32.0;
  }
  GetScreenRect();
  local_60 = (local_50 - local_58) * 0.0009765625;
  fStack_5c = (fStack_4c - fStack_54) * 0.0009765625;
  (**(code **)(*(long *)this + 0x30))(this,&local_60);
  iVar4 = 0;
  do {
    fStack_64 = (float)iVar4 / 200.0;
    Raindrop::Init((Raindrop *)&local_70,false);
    puVar1 = *(undefined8 **)(this + 0x180);
    if (puVar1 == *(undefined8 **)(this + 0x188)) {
      std::vector<Raindrop,std::allocator<Raindrop>>::_M_emplace_back_aux<Raindrop_const&>
                ((vector<Raindrop,std::allocator<Raindrop>> *)(this + 0x178),(Raindrop *)&local_70);
    }
    else {
      puVar1[1] = CONCAT44(fStack_64,uStack_68);
      *puVar1 = local_70;
                    /* catch() { ... } // from try @ 00affaac with catch @ 00b00160 */
      *(long *)(this + 0x180) = *(long *)(this + 0x180) + 0x10;
    }
    iVar4 = iVar4 + 1;
  } while (iVar4 != 200);
  if (lVar2 == local_48) {
                    /* catch() { ... } // from try @ 00affa1c with catch @ 00b00198 */
                    /* catch() { ... } // from try @ 00affa2c with catch @ 00b001a0 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

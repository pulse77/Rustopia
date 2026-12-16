/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Maw::Init(bool) */

void __thiscall Background_Maw::Init(Background_Maw *this,bool param_1)

{
  long lVar1;
  GameLogicComponent *this_00;
  long lVar2;
  int iVar3;
  int iVar4;
  float local_40;
  float fStack_3c;
  float local_38;
  float fStack_34;
  float local_30;
  float fStack_2c;
  long local_28;

  lVar1 = ___stack_chk_guard;
                    /* try { // try from 00b04fc4 to 00c04fdf has its CatchHandler @ 00b05580 */
  local_28 = ___stack_chk_guard;
                    /* try { // try from 00b04fe0 to 00c056d7 has its CatchHandler @ 00b04aa4 */
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar2 = GameLogicComponent::GetTileMap(this_00);
    iVar3 = *(int *)(lVar2 + 8);
    iVar4 = *(int *)(lVar2 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar3 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar4 * 32.0;
  }
  GetScreenRect();
  local_40 = (local_30 - local_38) * 0.0009765625;
  fStack_3c = (fStack_2c - fStack_34) * 0.0009765625;
  (**(code **)(*(long *)this + 0x30))(this,&local_40);
  *(undefined8 *)(this + 0x9c) = 0;
  *(undefined4 *)(this + 0xa4) = 0;
  if (lVar1 == local_28) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

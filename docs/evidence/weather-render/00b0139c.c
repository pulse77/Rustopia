/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Harvest::Init(bool) */

void __thiscall Background_Harvest::Init(Background_Harvest *this,bool param_1)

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
                    /* try { // try from 00b013a4 to 00c013ab has its CatchHandler @ 00b0316c */
  local_28 = ___stack_chk_guard;
  if (param_1) {
                    /* try { // try from 00b013c4 to 00c013cf has its CatchHandler @ 00b0291c */
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar2 = GameLogicComponent::GetTileMap(this_00);
                    /* try { // try from 00b013d0 to 00c013e3 has its CatchHandler @ 00b032dc */
    iVar3 = *(int *)(lVar2 + 8);
    iVar4 = *(int *)(lVar2 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
                    /* try { // try from 00b013ec to 00c01403 has its CatchHandler @ 00b032e4 */
    *(float *)(this + 0x38) = (float)iVar3 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar4 * 32.0;
  }
  GetScreenRect();
  local_40 = (local_30 - local_38) * 0.0009765625;
  fStack_3c = (fStack_2c - fStack_34) * 0.0009765625;
                    /* try { // try from 00b0142c to 00c0143f has its CatchHandler @ 00b0291c */
  (**(code **)(*(long *)this + 0x30))(this,&local_40);
  if (lVar1 == local_28) {
                    /* try { // try from 00b01440 to 00c01453 has its CatchHandler @ 00b0332c */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

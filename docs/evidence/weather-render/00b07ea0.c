/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Growch::Init(bool) */

void __thiscall Background_Growch::Init(Background_Growch *this,bool param_1)

{
  undefined8 *puVar1;
  long lVar2;
  Growch *this_00;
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
                    /* try { // try from 00b07eb0 to 00c07ec3 has its CatchHandler @ 00b08600 */
                    /* try { // try from 00b07ec4 to 00c07ed3 has its CatchHandler @ 00b08608 */
  local_38 = ___stack_chk_guard;
  *(undefined4 *)(this + 0x9c) = 0;
                    /* try { // try from 00b07ed4 to 00c07ee7 has its CatchHandler @ 00b08610 */
  *(undefined8 *)(this + 0xa4) = 0;
  this_00 = operator_new(0x1e0);
  Growch::Growch(this_00,(Background *)this);
                    /* try { // try from 00b07ee8 to 00c07ef3 has its CatchHandler @ 00b08618 */
  *(Growch **)(this + 0x120) = this_00;
  if (param_1) {
    this_01 = (GameLogicComponent *)GetGameLogic();
                    /* try { // try from 00b07ef4 to 00c07f4b has its CatchHandler @ 00b07c14 */
    lVar3 = GameLogicComponent::GetTileMap(this_01);
    iVar5 = *(int *)(lVar3 + 8);
    iVar7 = *(int *)(lVar3 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    lVar3 = *(long *)(this + 0x120);
    fVar8 = (float)iVar7 * 32.0;
    fVar6 = (float)iVar5 * 32.0;
    *(float *)(this + 0x38) = fVar6;
    *(float *)(this + 0x3c) = fVar8;
    *(float *)(lVar3 + 0x1b8) = (fVar6 + 0.0) * 0.5;
    *(float *)(lVar3 + 0x1bc) = (fVar8 + 0.0) * 0.5 + 6.0;
  }
                    /* try { // try from 00b07f4c to 00c07f5f has its CatchHandler @ 00b08664 */
  pcVar4 = *(code **)(*(long *)this + 0x30);
  lVar3 = GetCamera();
  local_40 = *(undefined4 *)(lVar3 + 0x20);
                    /* try { // try from 00b07f60 to 00c07f6f has its CatchHandler @ 00b0866c */
  local_3c = *(undefined4 *)(lVar3 + 0x24);
  (*pcVar4)(this,&local_40);
                    /* try { // try from 00b07f70 to 00c07f83 has its CatchHandler @ 00b08674 */
  GetCamera();
  WorldCamera::GetViewableWorldRect();
  iVar5 = 0xfa;
  do {
                    /* try { // try from 00b07f84 to 00c07f8f has its CatchHandler @ 00b0867c */
    uStack_78 = uStack_48;
    local_80 = local_50;
    Snowflake::Init((Snowflake *)&local_68,&local_80,0xffffffff);
    puVar1 = *(undefined8 **)(this + 0x140);
    if (puVar1 == *(undefined8 **)(this + 0x148)) {
      std::vector<Snowflake,std::allocator<Snowflake>>::_M_emplace_back_aux<Snowflake_const&>
                ((vector<Snowflake,std::allocator<Snowflake>> *)(this + 0x138),
                 (Snowflake *)&local_68);
    }
    else {
      *(undefined4 *)(puVar1 + 2) = local_58;
                    /* try { // try from 00b07fb0 to 00c07fc3 has its CatchHandler @ 00b085f0 */
      puVar1[1] = uStack_60;
      *puVar1 = local_68;
      *(long *)(this + 0x140) = *(long *)(this + 0x140) + 0x14;
                    /* try { // try from 00b07fc4 to 00c07fd7 has its CatchHandler @ 00b08428 */
    }
    iVar5 = iVar5 + -1;
                    /* try { // try from 00b07fd8 to 00c0805b has its CatchHandler @ 00b07c14 */
  } while (iVar5 != 0);
  if (lVar2 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Snow::Init(bool) */

void __thiscall Background_Snow::Init(Background_Snow *this,bool param_1)

{
  undefined8 *puVar1;
  long lVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  GameLogicComponent *this_00;
  long lVar7;
  code *pcVar8;
  int iVar9;
  int iVar10;
  undefined4 local_a8;
  undefined4 uStack_a4;
  undefined4 uStack_a0;
  undefined4 uStack_9c;
  undefined4 local_98;
  float local_90;
  float fStack_8c;
  float local_88;
  float fStack_84;
  undefined4 local_80;
  undefined4 local_7c;
  long local_78;

  lVar2 = ___stack_chk_guard;
                    /* try { // try from 00b05da4 to 00c05db7 has its CatchHandler @ 00b06a80 */
                    /* try { // try from 00b05dbc to 00c05dc7 has its CatchHandler @ 00b06a88 */
  local_78 = ___stack_chk_guard;
                    /* try { // try from 00b05dc8 to 00c05ddb has its CatchHandler @ 00b06a90 */
  *(undefined4 *)(this + 0x9c) = 0;
  *(undefined8 *)(this + 0xa4) = 0;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
                    /* try { // try from 00b05ddc to 00c05de7 has its CatchHandler @ 00b06a98 */
    lVar7 = GameLogicComponent::GetTileMap(this_00);
    iVar9 = *(int *)(lVar7 + 8);
    iVar10 = *(int *)(lVar7 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar9 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar10 * 32.0;
  }
  pcVar8 = *(code **)(*(long *)this + 0x30);
  lVar7 = GetCamera();
  local_80 = *(undefined4 *)(lVar7 + 0x20);
                    /* try { // try from 00b05e18 to 00c05e2b has its CatchHandler @ 00b06af0 */
  local_7c = *(undefined4 *)(lVar7 + 0x24);
                    /* try { // try from 00b05e2c to 00c05e3f has its CatchHandler @ 00b06af8 */
  (*pcVar8)(this,&local_80);
  GetCamera();
  WorldCamera::GetViewableWorldRect();
                    /* try { // try from 00b05e40 to 00c05e53 has its CatchHandler @ 00b06b00 */
  iVar9 = 0xfa;
                    /* try { // try from 00b05e58 to 00c05e7f has its CatchHandler @ 00b0676c */
  do {
    fVar6 = fStack_84;
    fVar5 = local_88;
    fVar4 = fStack_8c;
    fVar3 = local_90;
    RandomRange(0,4);
    local_98 = RandomRangeFloat(0.0,360.0);
                    /* try { // try from 00b05e80 to 00c05eab has its CatchHandler @ 00b056d8 */
    Random(2);
    local_a8 = RandomRangeFloat(fVar3,fVar5);
    uStack_a4 = RandomRangeFloat(fVar4,fVar6);
                    /* try { // try from 00b05eac to 00c05ebf has its CatchHandler @ 00b06b38 */
    uStack_a0 = RandomRangeFloat(-30.0,30.0);
                    /* try { // try from 00b05ec0 to 00c05ed3 has its CatchHandler @ 00b06b40 */
    uStack_9c = RandomRangeFloat(30.0,50.0);
    puVar1 = *(undefined8 **)(this + 0x128);
    if (puVar1 == *(undefined8 **)(this + 0x130)) {
      std::vector<Snowflake,std::allocator<Snowflake>>::_M_emplace_back_aux<Snowflake_const&>
                ((vector<Snowflake,std::allocator<Snowflake>> *)(this + 0x120),
                 (Snowflake *)&local_a8);
    }
    else {
      *(undefined4 *)(puVar1 + 2) = local_98;
      puVar1[1] = CONCAT44(uStack_9c,uStack_a0);
      *puVar1 = CONCAT44(uStack_a4,local_a8);
                    /* try { // try from 00b05ee8 to 00c05eff has its CatchHandler @ 00b06b48 */
      *(long *)(this + 0x128) = *(long *)(this + 0x128) + 0x14;
    }
                    /* try { // try from 00b05f00 to 00c069bf has its CatchHandler @ 00b056d8 */
    iVar9 = iVar9 + -1;
  } while (iVar9 != 0);
  if (lVar2 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

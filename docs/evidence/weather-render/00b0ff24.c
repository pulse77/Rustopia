
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_BalloonWarz::AddCloud(float, int, float, float, bool) */

void __thiscall
Background_BalloonWarz::AddCloud
          (Background_BalloonWarz *this,float param_1,int param_2,float param_3,float param_4,
          bool param_5)

{
  long lVar1;
  RenderObject *this_00;
  float fVar2;
  undefined4 uVar3;
  float local_d00;
  float local_cf8;
  float local_cec;
  float local_ce4;
  RenderObject aRStack_ce0 [1064];
  RenderObject aRStack_8b8 [1064];
  undefined8 local_490;
  undefined4 local_488;
  undefined4 local_484;
  int local_480;
  undefined1 local_47c;
  undefined1 local_47b;
  float local_478;
  undefined4 local_474;
  undefined4 local_470;
  undefined4 local_46c;
  undefined1 local_464;
  undefined1 local_463;
  undefined1 local_462;
  float local_460;
  float local_45c;
  float local_360;
  float local_35c;
  undefined4 local_2e0;
  undefined4 local_2dc;
  float local_260;
  float local_25c;
  float local_258;
  float local_254;
  undefined8 local_248;
  undefined4 local_1c8;
  undefined4 local_1c4;
  undefined4 local_1c0;
  undefined4 local_180;
  undefined4 local_17c;
  undefined4 local_178;
  undefined4 local_174;
  undefined4 local_170;
  undefined1 local_16b;
  undefined1 local_15b;
  undefined4 local_148;
  undefined4 local_108;
  undefined1 local_104;
  undefined1 local_f4;
  long local_68;
  
  lVar1 = ___stack_chk_guard;
                    /* try { // try from 00b0ff58 to 00c0ff67 has its CatchHandler @ 00b10260 */
  local_68 = ___stack_chk_guard;
                    /* try { // try from 00b0ff68 to 00c0ff83 has its CatchHandler @ 00b0fe44 */
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_490);
  local_490 = *(undefined8 *)(this + 0xa8);
  GetScreenRect();
                    /* try { // try from 00b0ff84 to 00c0ff97 has its CatchHandler @ 00b10298 */
                    /* try { // try from 00b0ff98 to 00c0ffe3 has its CatchHandler @ 00b0fe44 */
  local_254 = (local_ce4 - local_cec) * 0.5;
  local_260 = param_1 * -128.0;
  local_258 = 0.0;
  GetScreenRect();
  local_480 = (int)param_3;
  local_25c = param_1 * 128.0 + (local_cf8 - local_d00);
                    /* try { // try from 00b0ffe4 to 00c0fff7 has its CatchHandler @ 00b10308 */
  local_47c = 1;
  local_47b = 0;
  local_46c = 0x42800000;
  local_464 = 1;
  local_460 = (float)RandomRangeFloat(-50.0,-10.0);
                    /* try { // try from 00b10008 to 00c1001f has its CatchHandler @ 00b102d0 */
  local_460 = local_460 * param_1;
  local_45c = param_1 * 0.0;
  local_462 = 1;
  local_463 = 0;
                    /* try { // try from 00b10020 to 00c1038b has its CatchHandler @ 00b0fe44 */
  local_178 = 0;
  fVar2 = (float)RandomRangeFloat(0.75,1.25);
  local_35c = (float)RandomRangeFloat(0.75,1.25);
  local_360 = fVar2 * param_1;
  local_35c = local_35c * param_1;
  local_478 = param_1 * param_4;
  local_2e0 = 0;
  local_2dc = 0;
  local_474 = 0;
  local_470 = 0;
  local_108 = 0;
  local_15b = 0;
  local_148 = 0;
  local_16b = 1;
  local_1c8 = 1;
  local_1c4 = 1;
  local_248 = 0;
  uVar3 = RandomRangeFloat(local_260,local_25c);
  local_484 = RandomRangeFloat(local_258,local_254);
  local_180 = 0;
  local_1c0 = 0;
  local_17c = 1;
  local_108 = 0;
  local_104 = 0;
  local_f4 = 0;
  local_488 = uVar3;
  local_174 = uVar3;
  local_170 = local_484;
  if (param_5) {
    Background_Customizable::RenderObject::RenderObject(aRStack_8b8,(RenderObject *)&local_490);
    Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_8b8);
    this_00 = aRStack_8b8;
  }
  else {
    Background_Customizable::RenderObject::RenderObject(aRStack_ce0,(RenderObject *)&local_490);
    Background_Customizable::AddMidgroundObject((Background_Customizable *)this,aRStack_ce0);
    this_00 = aRStack_ce0;
  }
  Background_Customizable::RenderObject::~RenderObject(this_00);
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_490);
  if (lVar1 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}



/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Mascot::AddShamrock(float, int, float, float, bool, int, SurfaceAnim**, int, int,
   CL_Vec2<int>, CL_Vec2<int>) */

void __thiscall
Background_Mascot::AddShamrock
          (float param_1,float param_3,float param_4,Background_Mascot *this,int param_2,
          uint param_6_00,int param_6,long param_7,int param_8,int param_9,undefined4 *param_11,
          undefined4 *param_12)

{
  long lVar1;
  float fVar2;
  int iVar3;
  RenderObject *this_00;
  float fVar4;
  float local_d20;
  float local_d18;
  float local_d0c;
  float local_d04;
  RenderObject aRStack_d00 [1064];
  RenderObject aRStack_8d8 [1064];
  undefined8 local_4b0;
  float local_4a8;
  undefined4 local_4a4;
  int local_4a0;
  undefined1 local_49c;
  undefined1 local_49b;
  float local_498;
  undefined4 local_494;
  undefined4 local_490;
  undefined4 local_48c;
  undefined1 local_484;
  undefined1 local_483;
  undefined1 local_482;
  float local_480;
  float local_47c;
  undefined4 local_3f8;
  undefined4 local_3f4;
  float local_380;
  float local_37c;
  undefined4 local_300;
  undefined4 local_2fc;
  float local_280;
  float local_27c;
  float local_278;
  float local_274;
  undefined4 local_268;
  undefined4 local_264;
  undefined4 local_1e8;
  undefined4 local_1e4;
  undefined4 local_1e0;
  undefined4 local_1a0;
  undefined4 local_19c;
  undefined4 local_198;
  float local_194;
  undefined4 local_190;
  undefined1 local_18b;
  undefined1 local_17b;
  undefined4 local_168;
  undefined4 local_128;
  undefined1 local_124;
  undefined1 local_114;
  undefined4 local_104;
  undefined4 local_c4;
  long local_88;
  
  lVar1 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_4b0);
  local_4a0 = (int)param_3;
  iVar3 = RandomRange(param_8,param_9 + 1);
  local_4b0 = *(undefined8 *)(param_7 + (long)iVar3 * 8);
  GetScreenRect();
  local_280 = param_1 * -64.0;
  local_274 = param_1 * 64.0 + (local_d04 - local_d0c);
  local_278 = local_280;
  GetScreenRect();
  local_49c = 1;
  local_27c = param_1 * 64.0 + (local_d18 - local_d20);
  local_49b = 1;
  local_48c = 0x42800000;
  local_484 = 1;
  local_47c = (float)RandomRangeFloat(20.0,50.0);
  local_47c = local_47c * param_1;
  local_480 = param_1 * 0.0;
  local_482 = 1;
  local_483 = 1;
  local_198 = 0;
  local_380 = (float)RandomRangeFloat(0.2,0.3);
  local_380 = local_380 * param_1;
  local_498 = param_1 * param_4;
  local_300 = 0;
  local_2fc = 0;
  local_494 = 0;
  local_490 = 0;
  local_37c = local_380;
  local_128 = RandomRangeFloat(0.0,360.0);
  fVar2 = local_27c;
  fVar4 = local_280;
  local_17b = 1;
  local_168 = 0x42340000;
  local_18b = 1;
  local_1e8 = *param_11;
  local_1e4 = param_11[1];
  local_268 = *param_12;
  local_264 = param_12[1];
  local_4a4 = RandomRangeFloat(local_278,local_274);
  local_4a8 = fVar4 + (float)(param_2 + 1) * ((fVar2 - fVar4) / (float)param_6);
  local_1a0 = 0;
  local_1e0 = 0;
  local_19c = 1;
  local_194 = local_4a8;
  local_190 = local_4a4;
  local_128 = RandomRangeFloat(-30.0,30.0);
  local_124 = 0;
  local_114 = 0;
  local_104 = 0;
  fVar4 = (float)RandomRangeFloat(-1.0,1.0);
  local_3f4 = RandomRangeFloat(2250.0,3000.0);
  local_3f8 = 0xc1f00000;
  if (0.0 <= fVar4) {
    local_3f8 = 0x41f00000;
  }
  iVar3 = Random(4);
  local_c4 = *(undefined4 *)(this + (long)iVar3 * 4 + 0x294);
  if ((param_6_00 & 1) == 0) {
                    /* try { // try from 00bff24c to 00cff29b has its CatchHandler @ 00bff24c
                       catch() { ... } // from try @ 00bff24c with catch @ 00bff24c
                       catch() { ... } // from try @ 00bff62c with catch @ 00bff24c */
    Background_Customizable::RenderObject::RenderObject(aRStack_d00,(RenderObject *)&local_4b0);
    Background_Customizable::AddForegroundObject((Background_Customizable *)this,aRStack_d00);
    this_00 = aRStack_d00;
  }
  else {
    Background_Customizable::RenderObject::RenderObject(aRStack_8d8,(RenderObject *)&local_4b0);
    Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_8d8);
    this_00 = aRStack_8d8;
  }
  Background_Customizable::RenderObject::~RenderObject(this_00);
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_4b0);
  if (lVar1 == local_88) {
                    /* try { // try from 00bff29c to 00cff2a3 has its CatchHandler @ 00bffa9c */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}


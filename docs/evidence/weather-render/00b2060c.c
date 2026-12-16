
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_StPatricks::AddShamrock(float, int, float, float, bool, int) */

void __thiscall
Background_StPatricks::AddShamrock
          (Background_StPatricks *this,float param_1,int param_2,float param_3,float param_4,
          bool param_5,int param_6)

{
  long lVar1;
  float fVar2;
  int iVar3;
  RenderObject *this_00;
  float fVar4;
  float local_d10;
  float local_d08;
  float local_cfc;
  float local_cf4;
  RenderObject aRStack_cf0 [1064];
  RenderObject aRStack_8c8 [1064];
  undefined8 local_4a0;
  float local_498;
  undefined4 local_494;
  int local_490;
  undefined1 local_48c;
  undefined1 local_48b;
  float local_488;
  undefined4 local_484;
  undefined4 local_480;
  undefined4 local_47c;
  undefined1 local_474;
  undefined1 local_473;
  undefined1 local_472;
  float local_470;
  float local_46c;
  undefined4 local_3e8;
  undefined4 local_3e4;
  float local_370;
  float local_36c;
  undefined4 local_2f0;
  undefined4 local_2ec;
  float local_270;
  float local_26c;
  float local_268;
  float local_264;
  undefined8 local_258;
  undefined4 local_1d8;
  undefined4 local_1d4;
  undefined4 local_1d0;
  undefined4 local_190;
  undefined4 local_18c;
  undefined4 local_188;
  float local_184;
  undefined4 local_180;
  undefined1 local_17b;
  undefined1 local_16b;
  undefined4 local_158;
  undefined4 local_118;
  undefined1 local_114;
  undefined1 local_104;
  undefined4 local_f4;
  long local_78;
  
  lVar1 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_4a0);
  local_490 = (int)param_3;
  iVar3 = RandomRange(3,8);
  local_4a0 = *(undefined8 *)(this + (long)iVar3 * 8 + 0xa0);
  GetScreenRect();
  local_270 = param_1 * -64.0;
  local_264 = param_1 * 64.0 + (local_cf4 - local_cfc);
  local_268 = local_270;
  GetScreenRect();
  local_48c = 1;
  local_26c = param_1 * 64.0 + (local_d08 - local_d10);
  local_48b = 1;
  local_47c = 0x42800000;
  local_474 = 1;
  local_46c = (float)RandomRangeFloat(20.0,50.0);
  local_46c = local_46c * param_1;
  local_470 = param_1 * 0.0;
  local_472 = 1;
  local_473 = 1;
  local_188 = 0;
  local_370 = (float)RandomRangeFloat(0.2,0.3);
  local_370 = local_370 * param_1;
  local_488 = param_1 * param_4;
  local_2f0 = 0;
  local_2ec = 0;
  local_484 = 0;
  local_480 = 0;
  local_36c = local_370;
  local_118 = RandomRangeFloat(0.0,360.0);
  fVar2 = local_26c;
  fVar4 = local_270;
  local_16b = 1;
  local_158 = 0x42340000;
  local_17b = 1;
  local_1d8 = 1;
  local_1d4 = 1;
  local_258 = 0;
  local_494 = RandomRangeFloat(local_268,local_264);
  local_498 = fVar4 + (float)(param_2 + 1) * ((fVar2 - fVar4) / (float)param_6);
  local_190 = 0;
  local_1d0 = 0;
  local_18c = 1;
  local_184 = local_498;
  local_180 = local_494;
  local_118 = RandomRangeFloat(-30.0,30.0);
  local_114 = 0;
  local_104 = 0;
  local_f4 = 0;
  fVar4 = (float)RandomRangeFloat(-1.0,1.0);
  local_3e4 = RandomRangeFloat(2250.0,3000.0);
  local_3e8 = 0xc1f00000;
  if (0.0 <= fVar4) {
    local_3e8 = 0x41f00000;
  }
  if (param_5) {
    Background_Customizable::RenderObject::RenderObject(aRStack_8c8,(RenderObject *)&local_4a0);
    Background_Customizable::AddBackgroundObject((Background_Customizable *)this,aRStack_8c8);
    this_00 = aRStack_8c8;
  }
  else {
    Background_Customizable::RenderObject::RenderObject(aRStack_cf0,(RenderObject *)&local_4a0);
    Background_Customizable::AddForegroundObject((Background_Customizable *)this,aRStack_cf0);
    this_00 = aRStack_cf0;
  }
  Background_Customizable::RenderObject::~RenderObject(this_00);
  Background_Customizable::RenderObject::~RenderObject((RenderObject *)&local_4a0);
  if (lVar1 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}



/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Heart::AddHeart(float, int, float, float, bool) */

void __thiscall
Background_Heart::AddHeart
          (Background_Heart *this,float param_1,int param_2,float param_3,float param_4,bool param_5
          )

{
  long lVar1;
  float fVar2;
  int iVar3;
  RenderObject *this_00;
  float fVar4;
  float fVar5;
  float local_d00;
  float local_cf8;
  float local_cec;
  float local_ce4;
  RenderObject aRStack_ce0 [1064];
  RenderObject aRStack_8b8 [1064];
  undefined8 local_490;
  float local_488;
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
  undefined4 local_3d8;
  undefined4 local_3d4;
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
  float local_174;
  undefined4 local_170;
  undefined1 local_16b;
  undefined1 local_15b;
  undefined4 local_148;
  undefined4 local_108;
  undefined1 local_104;
  undefined1 local_f4;
  undefined4 local_e4;
  long local_68;
  
  lVar1 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  Background_Customizable::RenderObject::RenderObject((RenderObject *)&local_490);
  local_480 = (int)param_3;
  iVar3 = Random(6);
  local_490 = *(undefined8 *)(this + (long)iVar3 * 8 + 0x120);
  GetScreenRect();
  local_260 = param_1 * -64.0;
  local_254 = param_1 * 64.0 + (local_ce4 - local_cec);
  local_258 = local_260;
  GetScreenRect();
  local_47c = 1;
  local_25c = param_1 * 64.0 + (local_cf8 - local_d00);
  local_47b = 1;
  local_46c = 0x42800000;
  local_464 = 1;
  local_45c = (float)RandomRangeFloat(-50.0,-20.0);
  local_45c = local_45c * param_1;
  local_460 = param_1 * 0.0;
  local_462 = 1;
  local_463 = 1;
  local_178 = 0;
  fVar4 = (float)RandomRangeFloat(0.1,0.4);
  fVar2 = local_25c;
  fVar5 = local_260;
  local_360 = fVar4 * param_1 + fVar4 * param_1;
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
  local_35c = local_360;
  local_484 = RandomRangeFloat(local_258,local_254);
  local_488 = fVar5 + (float)(param_2 + 1) * (fVar2 - fVar5) * 0.015625;
  local_180 = 0;
  local_1c0 = 0;
  local_17c = 1;
  local_174 = local_488;
  local_170 = local_484;
  local_108 = RandomRangeFloat(-30.0,30.0);
  local_104 = 0;
  local_f4 = 0;
  local_e4 = 0;
  fVar5 = (float)RandomRangeFloat(-1.0,1.0);
  local_3d4 = RandomRangeFloat(2250.0,3000.0);
  local_3d8 = 0xc1f00000;
  if (0.0 <= fVar5) {
    local_3d8 = 0x41f00000;
  }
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


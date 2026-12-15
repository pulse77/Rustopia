/* WorldRenderer::InitWeather() */

void __thiscall WorldRenderer::InitWeather(WorldRenderer *this)

{
  undefined4 uVar1;

  uVar1 = World::GetActiveWeatherType(*(World **)(this + 8));
  ForceBackground(this,uVar1);
  return;
}

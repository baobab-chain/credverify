import { Module } from '@nestjs/common';
import { ConfigModule } from '@nestjs/config';
import { IssuersModule } from './issuers/issuers.module';
import { CredentialsModule } from './credentials/credentials.module';

@Module({
  imports: [
    ConfigModule.forRoot({ isGlobal: true }),
    IssuersModule,
    CredentialsModule,
  ],
})
export class AppModule {}
